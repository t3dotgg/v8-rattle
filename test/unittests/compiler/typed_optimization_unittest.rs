// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/typed-optimization-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrTypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest,
    UniquePtrTypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest,
    UniquePtrTypedOptimizationTestToBooleanWithAnyTest, UniquePtrTypedOptimizationTestToBooleanWithBooleanTest,
    UniquePtrTypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest,
    UniquePtrTypedOptimizationTestToBooleanWithNumberTest,
    UniquePtrTypedOptimizationTestToBooleanWithOrderedNumberTest,
    UniquePtrTypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest,
    UniquePtrTypedOptimizationTestToBooleanWithStringTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::graph_reducer::{GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::typed_optimization::TypedOptimization;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::test_::unittests::compiler::graph_unittest::TypedGraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_boolean_not, is_heap_constant, is_number_constant, is_number_equal, is_number_to_boolean,
    is_object_is_undetectable, is_reference_equal,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_typed_optimization_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false_2, assert_true, expect_eq_5,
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
pub struct TypedOptimizationTest {
    pub base: TypedGraphTest,
    pub simplified: SimplifiedOperatorBuilder,
    pub deps: CompilationDependencies,
}

rt::derives!(TypedOptimizationTest, base: TypedGraphTest);

impl TypedOptimizationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedGraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_VTABLE));
        self.simplified.construct(self.zone());
        self.deps.construct(self.broker(), self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_VTABLE));
        self.deps.destroy();
        TypedGraphTest::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
        rt::object!(
            jsgraph = JSGraph::construct(
                TestWithNativeContext::isolate(self),
                self.graph(),
                self.common(),
                javascript,
                self.simplified(),
                machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                self.broker(),
                Ptr::null(),
                Ptr::null()
            )
        );
        rt::object!(
            reducer = TypedOptimization::construct(graph_reducer.cast(), self.deps.p(), jsgraph, self.broker())
        );
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest),
    pub delete: unsafe fn(*mut TypedOptimizationTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTest),
    pub setup: unsafe fn(*mut TypedOptimizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_VTABLE: rt::Const<(rt::VTable<TypedOptimizationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedOptimizationTestVtable {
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

// -----------------------------------------------------------------------------
// ToBoolean

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithBooleanTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestToBooleanWithBooleanTest, base: TypedOptimizationTest);

impl TypedOptimizationTestToBooleanWithBooleanTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::boolean(), 0);
        let r = self.reduce(self.graph().new_node_with_node(self.simplified().to_boolean(), input));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 53);
        expect_eq_5!(
            input.p(),
            Ptr::to(&mut r.replacement()),
            c"input",
            c"r.replacement()",
            c"../../test/unittests/compiler/typed-optimization-unittest.cc",
            54
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithBoolean".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 50), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestToBooleanWithBooleanTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithBooleanTest>::new_typed_optimization_test_to_boolean_with_boolean_test())).0).release().cast())
    };
}

impl TypedOptimizationTestToBooleanWithBooleanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_BOOLEAN_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // ToBoolean
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithBooleanTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_BOOLEAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithBooleanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestToBooleanWithBooleanTestVtable {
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
pub struct TypedOptimizationTestToBooleanWithOrderedNumberTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestToBooleanWithOrderedNumberTest, base: TypedOptimizationTest);

impl TypedOptimizationTestToBooleanWithOrderedNumberTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::ordered_number(), 0);
        let r = self.reduce(self.graph().new_node_with_node(self.simplified().to_boolean(), input));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 60);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(input));
            rt::object!(Matcher<f64>, t_2 = <Matcher<f64>>::construct_from_value(0.0));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_constant(t_2));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_number_equal(t, t_3));
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_boolean_not(t_4));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_6)
            );
            t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(),
                    62,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_ordered_number_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithOrderedNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 57), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestToBooleanWithOrderedNumberTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithOrderedNumberTest>::new_typed_optimization_test_to_boolean_with_ordered_number_test())).0).release().cast())
    };
}

impl TypedOptimizationTestToBooleanWithOrderedNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithOrderedNumberTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub setup:
        unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithOrderedNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestToBooleanWithOrderedNumberTestVtable {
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
pub struct TypedOptimizationTestToBooleanWithNumberTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestToBooleanWithNumberTest, base: TypedOptimizationTest);

impl TypedOptimizationTestToBooleanWithNumberTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::number(), 0);
        let r = self.reduce(self.graph().new_node_with_node(self.simplified().to_boolean(), input));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 68);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(input));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_to_boolean(t));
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
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(),
                    69,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_number_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 65)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 65), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 65), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestToBooleanWithNumberTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithNumberTest>::new_typed_optimization_test_to_boolean_with_number_test())).0).release().cast())
    };
}

impl TypedOptimizationTestToBooleanWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithNumberTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestToBooleanWithNumberTestVtable {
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
pub struct TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest, base: TypedOptimizationTest);

impl TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::detectable_receiver_or_null(), 0);
        let r = self.reduce(self.graph().new_node_with_node(self.simplified().to_boolean(), input));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 75);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(input));
            rt::object!(Matcher<Ptr<Node>>, t_2 = self.is_null_constant());
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_reference_equal(t, t_2));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_boolean_not(t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(),
                    77,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_detectable_receiver_or_null_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithDetectableReceiverOrNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 72)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 72), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 72), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest>::new_typed_optimization_test_to_boolean_with_detectable_receiver_or_null_test())).0).release().cast())
    };
}

impl TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTestVtable {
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
pub struct TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest, base: TypedOptimizationTest);

impl TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::receiver_or_null_or_undefined(), 0);
        let r = self.reduce(self.graph().new_node_with_node(self.simplified().to_boolean(), input));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 83);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(input));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_object_is_undetectable(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_boolean_not(t_2));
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
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(),
                    84,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_receiver_or_null_or_undefined_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithReceiverOrNullOrUndefined".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 80)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 80), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 80), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest>::new_typed_optimization_test_to_boolean_with_receiver_or_null_or_undefined_test())).0).release().cast())
    };
}

impl TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTestVtable {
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
pub struct TypedOptimizationTestToBooleanWithStringTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestToBooleanWithStringTest, base: TypedOptimizationTest);

impl TypedOptimizationTestToBooleanWithStringTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::string(), 0);
        let r = self.reduce(self.graph().new_node_with_node(self.simplified().to_boolean(), input));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 90);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(input));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_2 = is_heap_constant(Handle_2::<HeapObject>::from_handle(
                    TestWithNativeContext::factory(self).empty_string()
                ))
            );
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_reference_equal(t, t_2));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_boolean_not(t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(),
                    93,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_string_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 87), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestToBooleanWithStringTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithStringTest>::new_typed_optimization_test_to_boolean_with_string_test())).0).release().cast())
    };
}

impl TypedOptimizationTestToBooleanWithStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithStringTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestToBooleanWithStringTestVtable {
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
pub struct TypedOptimizationTestToBooleanWithAnyTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestToBooleanWithAnyTest, base: TypedOptimizationTest);

impl TypedOptimizationTestToBooleanWithAnyTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::any(), 0);
        let r = self.reduce(self.graph().new_node_with_node(self.simplified().to_boolean(), input));
        assert_false_2!(
            r.changed(),
            c"../../test/unittests/compiler/typed-optimization-unittest.cc",
            c"r.Changed()",
            99
        );
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_any_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithAny".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 96), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestToBooleanWithAnyTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithAnyTest>::new_typed_optimization_test_to_boolean_with_any_test())).0).release().cast())
    };
}

impl TypedOptimizationTestToBooleanWithAnyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithAnyTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestToBooleanWithAnyTestVtable {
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

/// -----------------------------------------------------------------------------
/// reference_equal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest, base: TypedOptimizationTest);

impl TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest {
    pub unsafe fn test_body(&self) {
        let left = self.parameter_type(Type::boolean(), 0);
        let right = self.true_constant();
        let r = self.reduce(self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), left, right));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 109);
        rt::object!(AssertionResult, mut gtest_ar = gmock_matchers::make_predicate_formatter_from_matcher(left).call_3::<Ptr<Node>, true>(c"r.replacement()".p(), Ptr::to(&mut r.replacement())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(),
                    110,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_reference_equal_with_boolean_true_constant_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReferenceEqualWithBooleanTrueConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 104), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest>(TestFactoryImpl::<TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest>::new_typed_optimization_test_reference_equal_with_boolean_true_constant_test())).0).release().cast())
    };
}

impl TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // reference_equal
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTestVtable {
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
pub struct TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest {
    pub base: TypedOptimizationTest,
}

rt::derives!(TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest, base: TypedOptimizationTest);

impl TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest {
    pub unsafe fn test_body(&self) {
        let left = self.parameter_type(Type::boolean(), 0);
        let right = self.false_constant();
        let r = self.reduce(self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), left, right));
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc", c"r.Changed()", 118);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(left));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_boolean_not(t));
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
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(),
                    119,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_reference_equal_with_boolean_false_constant_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedOptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReferenceEqualWithBooleanFalseConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 113), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest>(TestFactoryImpl::<TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest>::new_typed_optimization_test_reference_equal_with_boolean_false_constant_test())).0).release().cast())
    };
}

impl TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedOptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTestVtable {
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
