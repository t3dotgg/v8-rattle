// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/redundancy-elimination-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrRedundancyEliminationTestCheckBoundsTest,
    UniquePtrRedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest,
    UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest,
    UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest,
    UniquePtrRedundancyEliminationTestCheckReceiverTest,
    UniquePtrRedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest,
    UniquePtrRedundancyEliminationTestCheckSymbolTest, UniquePtrRedundancyEliminationTestCheckedFloat64ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedFloat64ToInt64Test,
    UniquePtrRedundancyEliminationTestCheckedInt32ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedInt64ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedInt64ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedTaggedSignedToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToInt64Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedPointerTest,
    UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32Test,
    UniquePtrRedundancyEliminationTestCheckedUint32BoundsTest,
    UniquePtrRedundancyEliminationTestCheckedUint32ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedUint32ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedUint64BoundsTest,
    UniquePtrRedundancyEliminationTestCheckedUint64ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedUint64ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::redundancy_elimination::RedundancyElimination;
use crate::src::compiler::simplified_operator::{CheckTaggedInputMode, NumberOperationHint, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::compiler::turbofan_types::Type;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_speculative_number_add, is_speculative_number_equal, is_speculative_number_less_than,
    is_speculative_number_less_than_or_equal, is_speculative_number_subtract, is_speculative_small_integer_add,
    is_speculative_small_integer_subtract, is_speculative_to_number,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_redundancy_elimination_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, N__STATIC, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::NiceMock;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_4, expect_eq_5,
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
pub struct RedundancyEliminationTest {
    pub base: GraphTest,
    pub editor: NiceMock,
    pub vector_slot_pairs: vector<FeedbackSource, allocator<FeedbackSource>>,
    pub feedback2: FeedbackSource,
    pub javascript: JSOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub jsgraph: JSGraph,
    pub reducer: RedundancyElimination,
}

rt::derives!(RedundancyEliminationTest, base: GraphTest);

impl RedundancyEliminationTest {
    #[inline]
    pub unsafe fn construct(&self, num_parameters: i32) {
        GraphTest::construct(self, num_parameters);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_VTABLE));
        self.editor.construct();
        self.m().vector_slot_pairs = vector::<FeedbackSource, allocator<FeedbackSource>>::new();
        self.m().feedback2 = FeedbackSource::new();
        self.javascript.construct(self.zone());
        self.simplified.construct(self.zone());
        self.machine.construct(
            self.zone(),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        self.jsgraph.construct(
            TestWithNativeContext::isolate(self),
            self.graph(),
            self.common(),
            self.javascript.p(),
            self.simplified.p(),
            self.machine.p(),
        );
        self.reducer.construct(self.editor.p().cast(), self.jsgraph.p(), self.zone());
        // Initialize the {reducer} state for the Start node.
        self.reducer.reduce(self.graph().start());
        // Create a feedback vector with two CALL_IC slots.
        rt::local!(spec_ = FeedbackVectorSpec::construct(self.zone()));
        let slot1 = spec_.add_call_ic_slot();
        let slot2 = spec_.add_call_ic_slot();
        let feedback_vector = FeedbackVector::new_for_testing(TestWithNativeContext::isolate(self), spec_);
        self.vector_slot_pairs.push_back_move(FeedbackSource::new());
        {
            rt::local!(t, FeedbackSource);
            self.vector_slot_pairs.push_back_move(*{
                t.construct(feedback_vector, slot1);
                t
            });
        }
        rt::local!(t, FeedbackSource);
        self.vector_slot_pairs.push_back_move(*{
            t.construct(feedback_vector, slot2);
            t
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_VTABLE));
        self.reducer.destroy();
        self.jsgraph.destroy();
        self.vector_slot_pairs.destroy();
        self.editor.destroy();
        GraphTest::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction { self.reducer.reduce(node) }

    #[inline]
    pub unsafe fn vector_slot_pairs(&self) -> Ptr<vector<FeedbackSource, allocator<FeedbackSource>>> {
        self.vector_slot_pairs.p()
    }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestVtable {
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

pub static CHECK_FOR_MINUS_ZERO_MODES: rt::Const<[CheckForMinusZeroMode; 2]> =
    rt::Const::new([CheckForMinusZeroMode::CheckForMinusZero, CheckForMinusZeroMode::DontCheckForMinusZero]);

pub static CHECK_TAGGED_INPUT_MODES: rt::Const<[CheckTaggedInputMode; 2]> =
    rt::Const::new([CheckTaggedInputMode::Number, CheckTaggedInputMode::NumberOrOddball]);

pub static NUMBER_OPERATION_HINTS: rt::Const<[NumberOperationHint; 4]> = rt::Const::new([
    NumberOperationHint::SignedSmall,
    NumberOperationHint::SignedSmallInputs,
    NumberOperationHint::Number,
    NumberOperationHint::NumberOrOddball,
]);

// -----------------------------------------------------------------------------
// CheckBounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckBoundsTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckBoundsTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckBoundsTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        89,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    90,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let index = self.parameter(0);
                                    let length = self.parameter(1);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        index,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        99
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        100
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        index,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        105
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        106
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 88), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckBoundsTest>(TestFactoryImpl::<RedundancyEliminationTestCheckBoundsTest>::new_redundancy_elimination_test_check_bounds_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECK_BOUNDS_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // CheckBounds
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckBoundsTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckBoundsTestVtable {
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
// CheckNumber

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        115,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    116,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().check_smi(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        124
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        125
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().check_number(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        130
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        131
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_number_subsumed_by_check_smi_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckNumberSubsumedByCheckSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 114), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest>(TestFactoryImpl::<RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest>::new_redundancy_elimination_test_check_number_subsumed_by_check_smi_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // CheckNumber
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTestVtable {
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
// check_receiver

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckReceiverTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckReceiverTest {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        effect = self.graph().new_node_with_3_nodes(self.simplified().check_receiver(), value, effect, control);
        let check1 = effect;
        let r1 = self.reduce(check1);
        assert_true!(
            r1.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r1.Changed()",
            147
        );
        expect_eq_4!(
            Ptr::to(&mut r1.replacement()),
            check1.p(),
            c"r1.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            148
        );
        effect = self.graph().new_node_with_3_nodes(self.simplified().check_receiver(), value, effect, control);
        let check2 = effect;
        let r2 = self.reduce(check2);
        assert_true!(
            r2.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r2.Changed()",
            153
        );
        expect_eq_5!(
            Ptr::to(&mut r2.replacement()),
            check1.p(),
            c"r2.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            154
        );
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_receiver_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckReceiver".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 139), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckReceiverTest>(TestFactoryImpl::<RedundancyEliminationTestCheckReceiverTest>::new_redundancy_elimination_test_check_receiver_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckReceiverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // check_receiver
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckReceiverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckReceiverTestVtable {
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
// check_receiver_or_null_or_undefined

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().check_receiver_or_null_or_undefined(),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = self.reduce(check1);
        assert_true!(
            r1.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r1.Changed()",
            168
        );
        expect_eq_4!(
            Ptr::to(&mut r1.replacement()),
            check1.p(),
            c"r1.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            169
        );
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().check_receiver_or_null_or_undefined(),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = self.reduce(check2);
        assert_true!(
            r2.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r2.Changed()",
            174
        );
        expect_eq_5!(
            Ptr::to(&mut r2.replacement()),
            check1.p(),
            c"r2.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            175
        );
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_receiver_or_null_or_undefined_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckReceiverOrNullOrUndefined".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 160)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 160), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 160), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest>(TestFactoryImpl::<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest>::new_redundancy_elimination_test_check_receiver_or_null_or_undefined_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // check_receiver_or_null_or_undefined
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTestVtable {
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
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        effect = self.graph().new_node_with_3_nodes(self.simplified().check_receiver(), value, effect, control);
        let check1 = effect;
        let r1 = self.reduce(check1);
        assert_true!(
            r1.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r1.Changed()",
            187
        );
        expect_eq_4!(
            Ptr::to(&mut r1.replacement()),
            check1.p(),
            c"r1.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            188
        );
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().check_receiver_or_null_or_undefined(),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = self.reduce(check2);
        assert_true!(
            r2.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r2.Changed()",
            193
        );
        expect_eq_5!(
            Ptr::to(&mut r2.replacement()),
            check1.p(),
            c"r2.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            194
        );
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_receiver_or_null_or_undefined_subsumed_by_check_receiver_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 179)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 179), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 179), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest>(TestFactoryImpl::<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest>::new_redundancy_elimination_test_check_receiver_or_null_or_undefined_subsumed_by_check_receiver_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTestVtable {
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
// CheckString

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        202,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    {
                        let value = self.parameter(0);
                        let mut effect = self.graph().start();
                        let control = self.graph().start();
                        effect = self.graph().new_node_with_3_nodes(
                            self.simplified().check_internalized_string(),
                            value,
                            effect,
                            control,
                        );
                        let check1 = effect;
                        let r1 = self.reduce(check1);
                        assert_true!(
                            r1.changed(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                            c"r1.Changed()",
                            210
                        );
                        expect_eq_4!(
                            Ptr::to(&mut r1.replacement()),
                            check1.p(),
                            c"r1.replacement()",
                            c"check1",
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                            211
                        );
                        effect = self.graph().new_node_with_3_nodes(
                            self.simplified().check_string(feedback.p()),
                            value,
                            effect,
                            control,
                        );
                        let check2 = effect;
                        let r2 = self.reduce(check2);
                        assert_true!(
                            r2.changed(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                            c"r2.Changed()",
                            216
                        );
                        expect_eq_5!(
                            Ptr::to(&mut r2.replacement()),
                            check1.p(),
                            c"r2.replacement()",
                            c"check1",
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                            217
                        );
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_string_subsumed_by_check_internalized_string_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckStringSubsumedByCheckInternalizedString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 201), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest>(TestFactoryImpl::<RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest>::new_redundancy_elimination_test_check_string_subsumed_by_check_internalized_string_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // CheckString
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTestVtable {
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
// CheckSymbol

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckSymbolTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckSymbolTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckSymbolTest {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        effect = self.graph().new_node_with_3_nodes(self.simplified().check_symbol(), value, effect, control);
        let check1 = effect;
        let r1 = self.reduce(check1);
        assert_true!(
            r1.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r1.Changed()",
            232
        );
        expect_eq_4!(
            Ptr::to(&mut r1.replacement()),
            check1.p(),
            c"r1.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            233
        );
        effect = self.graph().new_node_with_3_nodes(self.simplified().check_symbol(), value, effect, control);
        let check2 = effect;
        let r2 = self.reduce(check2);
        assert_true!(
            r2.changed(),
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            c"r2.Changed()",
            238
        );
        expect_eq_5!(
            Ptr::to(&mut r2.replacement()),
            check1.p(),
            c"r2.replacement()",
            c"check1",
            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
            239
        );
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_symbol_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckSymbol".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 224)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 224), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 224), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckSymbolTest>(TestFactoryImpl::<RedundancyEliminationTestCheckSymbolTest>::new_redundancy_elimination_test_check_symbol_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckSymbolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // CheckSymbol
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckSymbolTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckSymbolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckSymbolTestVtable {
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
// CheckedFloat64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedFloat64ToInt32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedFloat64ToInt32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        246,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    247,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                    let mut mode_done = false;
                                    while !mode_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                248,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(mode),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !mode_done {
                                            {
                                                let value = self.parameter(0);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_float64_to_int32(mode, feedback1.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    257
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    258
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_float64_to_int32(mode, feedback2.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check2 = effect;
                                                let r2 = self.reduce(check2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    264
                                                );
                                                expect_eq_5!(
                                                    Ptr::to(&mut r2.replacement()),
                                                    check1.p(),
                                                    c"r2.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    265
                                                );
                                            }
                                            mode_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_float64_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedFloat64ToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 245)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 245), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 245), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedFloat64ToInt32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedFloat64ToInt32Test>::new_redundancy_elimination_test_checked_float64_to_int32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedFloat64ToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // CheckedFloat64ToInt32
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedFloat64ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedFloat64ToInt32TestVtable {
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
// checked_float64_to_int64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt64Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedFloat64ToInt64Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedFloat64ToInt64Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        275,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    276,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                    let mut mode_done = false;
                                    while !mode_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                277,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(mode),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !mode_done {
                                            {
                                                let value = self.parameter(0);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_float64_to_int64(mode, feedback1.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    286
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    287
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_float64_to_int64(mode, feedback2.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check2 = effect;
                                                let r2 = self.reduce(check2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    293
                                                );
                                                expect_eq_5!(
                                                    Ptr::to(&mut r2.replacement()),
                                                    check1.p(),
                                                    c"r2.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    294
                                                );
                                            }
                                            mode_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_float64_to_int64_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedFloat64ToInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 274)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 274), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 274), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedFloat64ToInt64Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedFloat64ToInt64Test>::new_redundancy_elimination_test_checked_float64_to_int64_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedFloat64ToInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_float64_to_int64
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedFloat64ToInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedFloat64ToInt64TestVtable {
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
// checked_int32_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt32ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedInt32ToTaggedSignedTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedInt32ToTaggedSignedTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        304,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    305,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_int32_to_tagged_signed(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        314
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        315
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_int32_to_tagged_signed(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        321
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        322
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_int32_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedInt32ToTaggedSigned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 303), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedInt32ToTaggedSignedTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedInt32ToTaggedSignedTest>::new_redundancy_elimination_test_checked_int32_to_tagged_signed_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedInt32ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_int32_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt32ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedInt32ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedInt32ToTaggedSignedTestVtable {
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
// checked_int64_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToInt32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedInt64ToInt32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedInt64ToInt32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        331,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    332,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_int64_to_int32(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        340
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        341
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_int64_to_int32(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        346
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        347
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_int64_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedInt64ToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 330)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 330), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 330), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedInt64ToInt32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedInt64ToInt32Test>::new_redundancy_elimination_test_checked_int64_to_int32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedInt64ToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_int64_to_int32
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedInt64ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedInt64ToInt32TestVtable {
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
// checked_int64_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedInt64ToTaggedSignedTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedInt64ToTaggedSignedTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        356,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    357,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_int64_to_tagged_signed(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        366
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        367
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_int64_to_tagged_signed(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        373
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        374
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_int64_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedInt64ToTaggedSigned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 355)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 355), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 355), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedInt64ToTaggedSignedTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedInt64ToTaggedSignedTest>::new_redundancy_elimination_test_checked_int64_to_tagged_signed_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedInt64ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_int64_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedInt64ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedInt64ToTaggedSignedTestVtable {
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
// checked_tagged_signed_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedSignedToInt32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedSignedToInt32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedSignedToInt32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        383,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    384,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_tagged_signed_to_int32(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        393
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        394
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_tagged_signed_to_int32(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        400
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        401
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_signed_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedSignedToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 382)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 382), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 382), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedSignedToInt32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedSignedToInt32Test>::new_redundancy_elimination_test_checked_tagged_signed_to_int32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedSignedToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_tagged_signed_to_int32
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedSignedToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedSignedToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedSignedToInt32TestVtable {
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
// checked_tagged_to_float64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToFloat64Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedToFloat64Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedToFloat64Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        410,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    411,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for mode in rt::values_in(CHECK_TAGGED_INPUT_MODES.p()) {
                                    let mut mode_done = false;
                                    while !mode_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                412,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(mode),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !mode_done {
                                            {
                                                let value = self.parameter(0);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_to_float64(mode, feedback1.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    421
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    422
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_to_float64(mode, feedback2.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check2 = effect;
                                                let r2 = self.reduce(check2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    428
                                                );
                                                expect_eq_5!(
                                                    Ptr::to(&mut r2.replacement()),
                                                    check1.p(),
                                                    c"r2.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    429
                                                );
                                            }
                                            mode_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_float64_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedToFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 409)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 409), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 409), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedToFloat64Test>::new_redundancy_elimination_test_checked_tagged_to_float64_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedToFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_tagged_to_float64
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToFloat64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToFloat64TestVtable {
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
pub struct RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        437,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    438,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    // If the check passed for CheckTaggedInputMode::kNumber, it'll
                                    // also pass later for CheckTaggedInputMode::kNumberOrOddball.
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified()
                                            .checked_tagged_to_float64(CheckTaggedInputMode::Number, feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        450
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        451
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_tagged_to_float64(
                                            CheckTaggedInputMode::NumberOrOddball,
                                            feedback2.p(),
                                        ),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        458
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        459
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_float64_subsubmed_by_checked_tagged_to_float64_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 436)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 436), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 436), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test>::new_redundancy_elimination_test_checked_tagged_to_float64_subsubmed_by_checked_tagged_to_float64_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64TestVtable {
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
// checked_tagged_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedToInt32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedToInt32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        468,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    469,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                    let mut mode_done = false;
                                    while !mode_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                470,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(mode),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !mode_done {
                                            {
                                                let value = self.parameter(0);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_to_int32(mode, feedback1.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    479
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    480
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_to_int32(mode, feedback2.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check2 = effect;
                                                let r2 = self.reduce(check2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    486
                                                );
                                                expect_eq_5!(
                                                    Ptr::to(&mut r2.replacement()),
                                                    check1.p(),
                                                    c"r2.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    487
                                                );
                                            }
                                            mode_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 467)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 467), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 467), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedToInt32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedToInt32Test>::new_redundancy_elimination_test_checked_tagged_to_int32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_tagged_to_int32
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToInt32TestVtable {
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
pub struct RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        495,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    496,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                    let mut mode_done = false;
                                    while !mode_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                497,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(mode),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !mode_done {
                                            {
                                                let value = self.parameter(0);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_signed_to_int32(feedback1.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    506
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    507
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_to_int32(mode, feedback2.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check2 = effect;
                                                let r2 = self.reduce(check2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    513
                                                );
                                                expect_eq_5!(
                                                    Ptr::to(&mut r2.replacement()),
                                                    check1.p(),
                                                    c"r2.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    514
                                                );
                                            }
                                            mode_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_int32_subsumed_by_checked_tagged_signed_to_int32_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 494)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 494), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 494), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test>::new_redundancy_elimination_test_checked_tagged_to_int32_subsumed_by_checked_tagged_signed_to_int32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub tear_down:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub test_body:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32TestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32TestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

// -----------------------------------------------------------------------------
// checked_tagged_to_int64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt64Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedToInt64Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedToInt64Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        524,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    525,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                    let mut mode_done = false;
                                    while !mode_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                526,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(mode),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !mode_done {
                                            {
                                                let value = self.parameter(0);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_to_int64(mode, feedback1.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    535
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    536
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().checked_tagged_to_int64(mode, feedback2.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check2 = effect;
                                                let r2 = self.reduce(check2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    542
                                                );
                                                expect_eq_5!(
                                                    Ptr::to(&mut r2.replacement()),
                                                    check1.p(),
                                                    c"r2.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    543
                                                );
                                            }
                                            mode_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_int64_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedToInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 523)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 523), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 523), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedToInt64Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedToInt64Test>::new_redundancy_elimination_test_checked_tagged_to_int64_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedToInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_tagged_to_int64
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToInt64TestVtable {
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
// checked_tagged_to_tagged_pointer

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedPointerTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedToTaggedPointerTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedToTaggedPointerTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        553,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    554,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_tagged_to_tagged_pointer(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        563
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        564
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_tagged_to_tagged_pointer(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        570
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        571
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_tagged_pointer_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedToTaggedPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 552)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 552), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 552), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedPointerTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedToTaggedPointerTest>::new_redundancy_elimination_test_checked_tagged_to_tagged_pointer_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedToTaggedPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_tagged_to_tagged_pointer
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedPointerTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToTaggedPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToTaggedPointerTestVtable {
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
// checked_tagged_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTaggedToTaggedSignedTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTaggedToTaggedSignedTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        580,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    581,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_tagged_to_tagged_signed(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        590
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        591
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_tagged_to_tagged_signed(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        597
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        598
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTaggedToTaggedSigned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 579)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 579), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 579), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedSignedTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedTaggedToTaggedSignedTest>::new_redundancy_elimination_test_checked_tagged_to_tagged_signed_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTaggedToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_tagged_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToTaggedSignedTestVtable {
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
// checked_truncate_tagged_to_word32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTruncateTaggedToWord32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        607,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    608,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for mode in rt::values_in(CHECK_TAGGED_INPUT_MODES.p()) {
                                    let mut mode_done = false;
                                    while !mode_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                609,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(mode),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !mode_done {
                                            {
                                                let value = self.parameter(0);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified()
                                                        .checked_truncate_tagged_to_word32(mode, feedback1.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    618
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    619
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified()
                                                        .checked_truncate_tagged_to_word32(mode, feedback2.p()),
                                                    value,
                                                    effect,
                                                    control,
                                                );
                                                let check2 = effect;
                                                let r2 = self.reduce(check2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    625
                                                );
                                                expect_eq_5!(
                                                    Ptr::to(&mut r2.replacement()),
                                                    check1.p(),
                                                    c"r2.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    626
                                                );
                                            }
                                            mode_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_truncate_tagged_to_word32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTruncateTaggedToWord32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 606)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 606), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 606), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTruncateTaggedToWord32Test>::new_redundancy_elimination_test_checked_truncate_tagged_to_word32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_truncate_tagged_to_word32
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTruncateTaggedToWord32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedTruncateTaggedToWord32TestVtable {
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
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        634,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    635,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    // If the check passed for CheckTaggedInputMode::kNumber, it'll
                                    // also pass later for CheckTaggedInputMode::kNumberOrOddball.
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_truncate_tagged_to_word32(
                                            CheckTaggedInputMode::Number,
                                            feedback1.p(),
                                        ),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        647
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        648
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_truncate_tagged_to_word32(
                                            CheckTaggedInputMode::NumberOrOddball,
                                            feedback2.p(),
                                        ),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        655
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        656
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_truncate_tagged_to_word32_subsumed_by_checked_truncate_tagged_to_word32_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 633)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 633), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 633), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test>::new_redundancy_elimination_test_checked_truncate_tagged_to_word32_subsumed_by_checked_truncate_tagged_to_word32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32TestVtable {
    pub destroy: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub delete: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub set_up: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub tear_down: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub test_body: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32TestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32TestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

// -----------------------------------------------------------------------------
// checked_uint32_bounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32BoundsTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedUint32BoundsTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedUint32BoundsTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        665,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    666,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let index = self.parameter(0);
                                    let length = self.parameter(1);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .checked_uint32_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        index,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        676
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        677
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .checked_uint32_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        index,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        683
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        684
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint32_bounds_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedUint32Bounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 664)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 664), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 664), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedUint32BoundsTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedUint32BoundsTest>::new_redundancy_elimination_test_checked_uint32_bounds_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedUint32BoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_uint32_bounds
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32BoundsTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint32BoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedUint32BoundsTestVtable {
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
// CheckedUint32ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToInt32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedUint32ToInt32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedUint32ToInt32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        693,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    694,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint32_to_int32(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        703
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        704
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint32_to_int32(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        710
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        711
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint32_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedUint32ToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 692)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 692), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 692), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedUint32ToInt32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedUint32ToInt32Test>::new_redundancy_elimination_test_checked_uint32_to_int32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedUint32ToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // CheckedUint32ToInt32
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint32ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedUint32ToInt32TestVtable {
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
// checked_uint32_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedUint32ToTaggedSignedTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedUint32ToTaggedSignedTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        720,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    721,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint32_to_tagged_signed(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        730
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        731
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint32_to_tagged_signed(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        737
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        738
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint32_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedUint32ToTaggedSigned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 719)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 719), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 719), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedUint32ToTaggedSignedTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedUint32ToTaggedSignedTest>::new_redundancy_elimination_test_checked_uint32_to_tagged_signed_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedUint32ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_uint32_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint32ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedUint32ToTaggedSignedTestVtable {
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
// checked_uint64_bounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64BoundsTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedUint64BoundsTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedUint64BoundsTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        747,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    748,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let index = self.parameter(0);
                                    let length = self.parameter(1);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .checked_uint64_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        index,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        758
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        759
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .checked_uint64_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        index,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        765
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        766
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint64_bounds_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedUint64Bounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 746)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 746), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 746), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedUint64BoundsTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedUint64BoundsTest>::new_redundancy_elimination_test_checked_uint64_bounds_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedUint64BoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_uint64_bounds
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64BoundsTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint64BoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedUint64BoundsTestVtable {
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
// checked_uint64_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToInt32Test {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedUint64ToInt32Test, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedUint64ToInt32Test {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        775,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    776,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint64_to_int32(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        785
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        786
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint64_to_int32(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        792
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        793
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint64_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedUint64ToInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 774)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 774), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 774), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedUint64ToInt32Test>(TestFactoryImpl::<RedundancyEliminationTestCheckedUint64ToInt32Test>::new_redundancy_elimination_test_checked_uint64_to_int32_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedUint64ToInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_uint64_to_int32
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint64ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedUint64ToInt32TestVtable {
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
// checked_uint64_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestCheckedUint64ToTaggedSignedTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestCheckedUint64ToTaggedSignedTest {
    pub unsafe fn test_body(&self) {
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        802,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    803,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let value = self.parameter(0);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint64_to_tagged_signed(feedback1.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        812
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        813
                                    );
                                    effect = self.graph().new_node_with_3_nodes(
                                        self.simplified().checked_uint64_to_tagged_signed(feedback2.p()),
                                        value,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        819
                                    );
                                    expect_eq_5!(
                                        Ptr::to(&mut r2.replacement()),
                                        check1.p(),
                                        c"r2.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        820
                                    );
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint64_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedUint64ToTaggedSigned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 801)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 801), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 801), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestCheckedUint64ToTaggedSignedTest>(TestFactoryImpl::<RedundancyEliminationTestCheckedUint64ToTaggedSignedTest>::new_redundancy_elimination_test_checked_uint64_to_tagged_signed_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestCheckedUint64ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // checked_uint64_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint64ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestCheckedUint64ToTaggedSignedTestVtable {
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
// speculative_number_equal

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        831,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    832,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let lhs = self.parameter_type(Type::any(), 0);
                                    let rhs = self.parameter_type(Type::any(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        842
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        843
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        rhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        848
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r2.replacement()),
                                        check2.p(),
                                        c"r2.replacement()",
                                        c"check2",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        849
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_number_equal(NumberOperationHint::SignedSmall),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let cmp3 = effect;
                                    let r3 = self.reduce(cmp3);
                                    assert_true!(
                                        r3.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r3.Changed()",
                                        856
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(
                                                NumberOperationHint::SignedSmall
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(check2)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_equal(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r3.replacement()".p(), Ptr::to(&mut r3.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                859,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_equal_with_check_bounds_better_type_test_test_info()
{
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberEqualWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 829)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 829), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 829), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_number_equal_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_number_equal
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTestVtable {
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
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        867,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    868,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let lhs = self.parameter_type(Type::unsigned_small(), 0);
                                    let rhs = self.parameter_type(Type::unsigned_small(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        878
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        879
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        rhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        884
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r2.replacement()),
                                        check2.p(),
                                        c"r2.replacement()",
                                        c"check2",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        885
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_number_equal(NumberOperationHint::SignedSmall),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let cmp3 = effect;
                                    let r3 = self.reduce(cmp3);
                                    assert_true!(
                                        r3.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r3.Changed()",
                                        892
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(
                                                NumberOperationHint::SignedSmall
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_equal(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r3.replacement()".p(), Ptr::to(&mut r3.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                895,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_equal_with_check_bounds_same_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberEqualWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 865)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 865), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 865), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_number_equal_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTestVtable {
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
// speculative_number_less_than

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        906,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    907,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let lhs = self.parameter_type(Type::any(), 0);
                                    let rhs = self.parameter_type(Type::any(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        917
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        918
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        rhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        923
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r2.replacement()),
                                        check2.p(),
                                        c"r2.replacement()",
                                        c"check2",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        924
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .speculative_number_less_than(NumberOperationHint::SignedSmall),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let cmp3 = effect;
                                    let r3 = self.reduce(cmp3);
                                    assert_true!(
                                        r3.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r3.Changed()",
                                        931
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(
                                                NumberOperationHint::SignedSmall
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(check2)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_less_than(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r3.replacement()".p(), Ptr::to(&mut r3.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                934,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberLessThanWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 904)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 904), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 904), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_number_less_than
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTestVtable {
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
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        942,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    943,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let lhs = self.parameter_type(Type::unsigned_small(), 0);
                                    let rhs = self.parameter_type(Type::unsigned_small(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        953
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        954
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        rhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        959
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r2.replacement()),
                                        check2.p(),
                                        c"r2.replacement()",
                                        c"check2",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        960
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .speculative_number_less_than(NumberOperationHint::SignedSmall),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let cmp3 = effect;
                                    let r3 = self.reduce(cmp3);
                                    assert_true!(
                                        r3.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r3.Changed()",
                                        967
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(
                                                NumberOperationHint::SignedSmall
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_less_than(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r3.replacement()".p(), Ptr::to(&mut r3.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                970,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberLessThanWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 940)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 940), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 940), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTestVtable {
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
// speculative_number_less_than_or_equal

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        981,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    982,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let lhs = self.parameter_type(Type::any(), 0);
                                    let rhs = self.parameter_type(Type::any(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        992
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        993
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        rhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        998
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r2.replacement()),
                                        check2.p(),
                                        c"r2.replacement()",
                                        c"check2",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        999
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .speculative_number_less_than_or_equal(NumberOperationHint::SignedSmall),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let cmp3 = effect;
                                    let r3 = self.reduce(cmp3);
                                    assert_true!(
                                        r3.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r3.Changed()",
                                        1006
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(
                                                NumberOperationHint::SignedSmall
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(check2)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_less_than_or_equal(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r3.replacement()".p(), Ptr::to(&mut r3.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1009,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 979)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 979), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 979), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_number_less_than_or_equal
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub tear_down:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub test_body:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1017,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1018,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                {
                                    let lhs = self.parameter_type(Type::unsigned_small(), 0);
                                    let rhs = self.parameter_type(Type::unsigned_small(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1028
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1029
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback2.p(), BytecodeGraphBuilderFlags::new()),
                                        rhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check2 = effect;
                                    let r2 = self.reduce(check2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1034
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r2.replacement()),
                                        check2.p(),
                                        c"r2.replacement()",
                                        c"check2",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1035
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified()
                                            .speculative_number_less_than_or_equal(NumberOperationHint::SignedSmall),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let cmp3 = effect;
                                    let r3 = self.reduce(cmp3);
                                    assert_true!(
                                        r3.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r3.Changed()",
                                        1042
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(
                                                NumberOperationHint::SignedSmall
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_less_than_or_equal(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r3.replacement()".p(), Ptr::to(&mut r3.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1045,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1015)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1015), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1015), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTestVtable {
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
// speculative_number_add

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1056,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1057,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::any(), 0);
                                    let rhs = self.parameter_type(Type::any(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1067
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1068
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_number_add(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let add2 = effect;
                                    let r2 = self.reduce(add2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1073
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_add(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1075,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_add_with_check_bounds_better_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberAddWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1054)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1054), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1054), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_number_add_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_number_add
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTestVtable {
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
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1082,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1083,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::range_f64(42.0, 42.0, self.zone()), 0);
                                    let rhs = self.parameter_type(Type::any(), 0);
                                    let length = self.parameter_type(Type::unsigned31(), 1);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1093
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1094
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_number_add(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let add2 = effect;
                                    let r2 = self.reduce(add2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1099
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_add(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1101,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_add_with_check_bounds_same_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberAddWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1080)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1080), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1080), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_number_add_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTestVtable {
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
// speculative_number_subtract

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1112,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1113,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::any(), 0);
                                    let rhs = self.parameter_type(Type::any(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1123
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1124
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_number_subtract(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let subtract2 = effect;
                                    let r2 = self.reduce(subtract2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1130
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_subtract(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1132,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberSubtractWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1110)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1110), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1110), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_number_subtract
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTestVtable {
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
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1140,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1141,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::range_f64(42.0, 42.0, self.zone()), 0);
                                    let rhs = self.parameter_type(Type::any(), 0);
                                    let length = self.parameter_type(Type::unsigned31(), 1);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1151
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1152
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_number_subtract(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let subtract2 = effect;
                                    let r2 = self.reduce(subtract2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1158
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_number_subtract(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1160,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_same_type_test_test_info()
{
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeNumberSubtractWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1138)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1138), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1138), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTestVtable {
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
// speculative_small_integer_add

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1171,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1172,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::any(), 0);
                                    let rhs = self.parameter_type(Type::any(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1182
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1183
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_small_integer_add(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let add2 = effect;
                                    let r2 = self.reduce(add2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1189
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_small_integer_add(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1191,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeSmallIntegerAddWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1169)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1169), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_small_integer_add
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTestVtable {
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
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1199,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1200,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::range_f64(42.0, 42.0, self.zone()), 0);
                                    let rhs = self.parameter_type(Type::any(), 0);
                                    let length = self.parameter_type(Type::unsigned31(), 1);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1210
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1211
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_small_integer_add(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let add2 = effect;
                                    let r2 = self.reduce(add2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1217
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_small_integer_add(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1219,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeSmallIntegerAddWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1197)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1197), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1197), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTestVtable {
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
// speculative_small_integer_subtract

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1230,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1231,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::any(), 0);
                                    let rhs = self.parameter_type(Type::any(), 1);
                                    let length = self.parameter_type(Type::unsigned31(), 2);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1241
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1242
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_small_integer_subtract(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let subtract2 = effect;
                                    let r2 = self.reduce(subtract2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1248
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_small_integer_subtract(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1250,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1228)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1228), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1228), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_small_integer_subtract
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub tear_down:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub test_body:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<
        (rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTestVtable>,),
    > = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTestVtable {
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
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback_done = false;
            while !feedback_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1258,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"feedback\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback_done {
                    for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1259,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let lhs = self.parameter_type(Type::range_f64(42.0, 42.0, self.zone()), 0);
                                    let rhs = self.parameter_type(Type::any(), 0);
                                    let length = self.parameter_type(Type::unsigned31(), 1);
                                    let mut effect = self.graph().start();
                                    let control = self.graph().start();
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().check_bounds(feedback.p(), BytecodeGraphBuilderFlags::new()),
                                        lhs,
                                        length,
                                        effect,
                                        control,
                                    );
                                    let check1 = effect;
                                    let r1 = self.reduce(check1);
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r1.Changed()",
                                        1269
                                    );
                                    expect_eq_4!(
                                        Ptr::to(&mut r1.replacement()),
                                        check1.p(),
                                        c"r1.replacement()",
                                        c"check1",
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        1270
                                    );
                                    effect = self.graph().new_node_with_4_nodes(
                                        self.simplified().speculative_small_integer_subtract(hint),
                                        lhs,
                                        rhs,
                                        effect,
                                        control,
                                    );
                                    let subtract2 = effect;
                                    let r2 = self.reduce(subtract2);
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                        c"r2.Changed()",
                                        1276
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<NumberOperationHint>,
                                            t = <Matcher<NumberOperationHint>>::construct_from_value(hint)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_6 = is_speculative_small_integer_subtract(t, t_2, t_3, t_4, t_5)
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_7 = make_predicate_formatter_from_matcher(t_6)
                                        );
                                        t_7.call(gtest_ar.p(), c"r2.replacement()".p(), Ptr::to(&mut r2.replacement()));
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1278,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                hint_done = true;
                            }
                        }
                    }
                    feedback_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeSmallIntegerSubtractWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1256)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1256), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTestVtable {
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
// speculative_to_number

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1289,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1290,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                                    let mut hint_done = false;
                                    while !hint_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1291,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(hint),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !hint_done {
                                            {
                                                let index = self.parameter_type(Type::any(), 0);
                                                let length = self.parameter_type(Type::unsigned31(), 1);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_4_nodes(
                                                    self.simplified()
                                                        .check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                                    index,
                                                    length,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    1301
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    1302
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().speculative_to_number(hint, feedback2.p()),
                                                    index,
                                                    effect,
                                                    control,
                                                );
                                                let to_number2 = effect;
                                                let r2 = self.reduce(to_number2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    1308
                                                );
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::object!(
                                                        Matcher<Ptr<Node>>,
                                                        t = <Matcher<Ptr<Node>>>::construct_from_value(check1)
                                                    );
                                                    rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
                                                    rt::object!(
                                                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                                        t_3 = make_predicate_formatter_from_matcher(t_2)
                                                    );
                                                    t_3.call(
                                                        gtest_ar.p(),
                                                        c"r2.replacement()".p(),
                                                        Ptr::to(&mut r2.replacement()),
                                                    );
                                                }
                                                let _gtest_ar = rt::guard(gtest_ar.p());
                                                if !gtest_ar.to_bool() {
                                                    rt::object!(t = Message::construct());
                                                    rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1309, gtest_ar.failure_message()));
                                                    t_2.assign(t);
                                                }
                                            }
                                            hint_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_to_number_with_check_bounds_better_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeToNumberWithCheckBoundsBetterType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1287)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1287), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1287), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_to_number_with_check_bounds_better_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // speculative_to_number
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTestVtable {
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
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

rt::derives!(RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest, base: RedundancyEliminationTest);

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            typer = Typer::construct(
                self.broker(),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                self.graph(),
                self.tick_counter()
            )
        );
        let range = self.vector_slot_pairs();
        for feedback1 in rt::values(range.begin().__i, range.end().__i) {
            let mut feedback1_done = false;
            while !feedback1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                        1317,
                        t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(feedback1.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !feedback1_done {
                    let range_2 = self.vector_slot_pairs();
                    for feedback2 in rt::values(range_2.begin().__i, range_2.end().__i) {
                        let mut feedback2_done = false;
                        while !feedback2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                    1318,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"feedback2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(feedback2.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !feedback2_done {
                                for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                                    let mut hint_done = false;
                                    while !hint_done {
                                        rt::local!(gtest_trace_3, ScopedTrace);
                                        {
                                            rt::object!(t = Message::construct());
                                            gtest_trace_3.construct_message(
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(),
                                                1319,
                                                t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                    .shl_2(hint),
                                            );
                                        }
                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                        while !hint_done {
                                            {
                                                let index =
                                                    self.parameter_type(Type::range_f64(42.0, 42.0, self.zone()), 0);
                                                let length = self.parameter_type(Type::unsigned31(), 1);
                                                let mut effect = self.graph().start();
                                                let control = self.graph().start();
                                                effect = self.graph().new_node_with_4_nodes(
                                                    self.simplified()
                                                        .check_bounds(feedback1.p(), BytecodeGraphBuilderFlags::new()),
                                                    index,
                                                    length,
                                                    effect,
                                                    control,
                                                );
                                                let check1 = effect;
                                                let r1 = self.reduce(check1);
                                                assert_true!(
                                                    r1.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r1.Changed()",
                                                    1329
                                                );
                                                expect_eq_4!(
                                                    Ptr::to(&mut r1.replacement()),
                                                    check1.p(),
                                                    c"r1.replacement()",
                                                    c"check1",
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    1330
                                                );
                                                effect = self.graph().new_node_with_3_nodes(
                                                    self.simplified().speculative_to_number(hint, feedback2.p()),
                                                    index,
                                                    effect,
                                                    control,
                                                );
                                                let to_number2 = effect;
                                                let r2 = self.reduce(to_number2);
                                                assert_true!(
                                                    r2.changed(),
                                                    c"../../test/unittests/compiler/redundancy-elimination-unittest.cc",
                                                    c"r2.Changed()",
                                                    1336
                                                );
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::object!(
                                                        Matcher<Ptr<Node>>,
                                                        t = <Matcher<Ptr<Node>>>::construct_from_value(index)
                                                    );
                                                    rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
                                                    rt::object!(
                                                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                                        t_3 = make_predicate_formatter_from_matcher(t_2)
                                                    );
                                                    t_3.call(
                                                        gtest_ar.p(),
                                                        c"r2.replacement()".p(),
                                                        Ptr::to(&mut r2.replacement()),
                                                    );
                                                }
                                                let _gtest_ar = rt::guard(gtest_ar.p());
                                                if !gtest_ar.to_bool() {
                                                    rt::object!(t = Message::construct());
                                                    rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1337, gtest_ar.failure_message()));
                                                    t_2.assign(t);
                                                }
                                            }
                                            hint_done = true;
                                        }
                                    }
                                }
                                feedback2_done = true;
                            }
                        }
                    }
                    feedback1_done = true;
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_to_number_with_check_bounds_same_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedundancyEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeculativeToNumberWithCheckBoundsSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1315)).0), get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1315), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".p(), 1315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest>(TestFactoryImpl::<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_to_number_with_check_bounds_same_type_test())).0).release().cast())
    };
}

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RedundancyEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RedundancyEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTestVtable {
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
