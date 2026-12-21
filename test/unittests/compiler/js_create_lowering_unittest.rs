// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-create-lowering-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedMappedTest,
    UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest,
    UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest,
    UniquePtrJSCreateLoweringTestJSCreateCatchContextTest,
    UniquePtrJSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest,
    UniquePtrJSCreateLoweringTestJSCreateTest, UniquePtrJSCreateLoweringTestJSCreateWithContextTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{CreateArgumentsType, ScopeType};
use crate::src::compiler::common_operator::SparseInputMask;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::graph_reducer::{GraphReducer, Reduction};
use crate::src::compiler::js_create_lowering::JSCreateLowering;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_types::Type;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::compiler::graph_unittest::TypedGraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_allocate, is_begin_region, is_finish_region, is_number_constant,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_js_create_lowering_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, N__STATIC, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true,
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
pub struct JSCreateLoweringTest {
    pub base: TypedGraphTest,
    pub javascript: JSOperatorBuilder,
    pub deps: CompilationDependencies,
}

rt::derives!(JSCreateLoweringTest, base: TypedGraphTest);

impl JSCreateLoweringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedGraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_VTABLE));
        self.javascript.construct(self.zone());
        self.deps.construct(self.broker(), self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_VTABLE));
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
        rt::local!(simplified = SimplifiedOperatorBuilder::construct(self.zone()));
        rt::object!(
            jsgraph = JSGraph::construct(
                TestWithNativeContext::isolate(self),
                self.graph(),
                self.common(),
                self.javascript(),
                simplified,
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
        let reducer = JSCreateLowering::new(graph_reducer.cast(), jsgraph, self.broker(), self.zone());
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn frame_state(
        &self,
        shared: Handle_2<SharedFunctionInfo>,
        outer_frame_state: Ptr<Node>,
        parameter_count: i32,
    ) -> Ptr<Node> {
        let state_values = self.graph().new_node_2(self.common().state_values(0, SparseInputMask::dense()));
        self.graph().new_node_with_6_nodes(
            self.common().frame_state(
                BytecodeOffset::none(),
                OutputFrameStateCombine::ignore(),
                self.common().create_frame_state_function_info(
                    FrameStateType::UnoptimizedFunction,
                    parameter_count as u16,
                    0,
                    0,
                    shared,
                    Handle_2::new(),
                ),
            ),
            state_values,
            state_values,
            state_values,
            self.number_constant(0.0),
            self.undefined_constant(),
            outer_frame_state,
        )
    }

    #[inline]
    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.javascript.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTest),
    pub setup: unsafe fn(*mut JSCreateLoweringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_VTABLE: rt::Const<(rt::VTable<JSCreateLoweringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSCreateLoweringTestVtable {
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
// JSCreate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateTest {
    pub base: JSCreateLoweringTest,
}

rt::derives!(JSCreateLoweringTestJSCreateTest, base: JSCreateLoweringTest);

impl JSCreateLoweringTestJSCreateTest {
    pub unsafe fn test_body(&self) {
        let function =
            self.canonical_handle::<JSFunction>(TestWithNativeContext::isolate(self).object_function().deref());
        let target = self
            .graph()
            .new_node_2(self.common().heap_constant(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(function))));
        let context = self.parameter_type(Type::any(), 0);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_6_nodes(
            self.javascript().create(),
            target,
            target,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-create-lowering-unittest.cc", c"r.Changed()", 76);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<f64>,
                t = <Matcher<f64>>::construct_from_value(function.initial_map().instance_size() as f64)
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(effect));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_begin_region(t_3));
            rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(control));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_allocate(t_2, t_4, t_8));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_9 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_finish_region(t_7, t_9));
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
                    c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                    82,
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
            Ptr::to(&mut rt::scoped(string::with_value(c"JSCreateLoweringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"JSCreate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    67,
                ))
                .0,
            ),
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                67,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                67,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJSCreateLoweringTestJSCreateTest>(
                    TestFactoryImpl::<JSCreateLoweringTestJSCreateTest>::new_js_create_lowering_test_js_create_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JSCreateLoweringTestJSCreateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCreateLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_JS_CREATE_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSCreate
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCreateLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTestJSCreateTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTestJSCreateTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTestJSCreateTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTestJSCreateTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTestJSCreateTest),
    pub setup: unsafe fn(*mut JSCreateLoweringTestJSCreateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTestJSCreateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringTestJSCreateTestVtable {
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
// JSCreateArguments

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest {
    pub base: JSCreateLoweringTest,
}

rt::derives!(JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest, base: JSCreateLoweringTest);

impl JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest {
    pub unsafe fn test_body(&self) {
        let closure = self.parameter_type(Type::any(), 0);
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let shared = self
            .canonical_handle::<SharedFunctionInfo>(TestWithNativeContext::isolate(self).regexp_function().shared());
        let frame_state_outer = self.frame_state(shared, self.graph().start(), 1);
        let frame_state_inner = self.frame_state(shared, frame_state_outer, 1);
        let r = self.reduce(self.graph().new_node_with_4_nodes(
            self.javascript().create_arguments(CreateArgumentsType::MappedArguments),
            closure,
            context,
            frame_state_inner,
            effect,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-create-lowering-unittest.cc", c"r.Changed()", 99);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(JSSloppyArgumentsObject::SIZE as f64));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(
                Matcher<Ptr<Node>>,
                t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_allocate(t_2, t_3, t_4));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_8 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_finish_region(t_7, t_8));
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
                    c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                    104,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_MAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_arguments_inlined_mapped_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_MAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCreateLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSCreateArgumentsInlinedMapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_js_create_lowering_test(), SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 88), SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedMappedTest>(TestFactoryImpl::<JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest>::new_js_create_lowering_test_js_create_arguments_inlined_mapped_test())).0).release().cast())
    };
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCreateLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_MAPPED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSCreateArguments
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCreateLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedMappedTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest),
    pub setup:
        unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_MAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTestJSCreateArgumentsInlinedMappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringTestJSCreateArgumentsInlinedMappedTestVtable {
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
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest {
    pub base: JSCreateLoweringTest,
}

rt::derives!(JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest, base: JSCreateLoweringTest);

impl JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest {
    pub unsafe fn test_body(&self) {
        let closure = self.parameter_type(Type::any(), 0);
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let shared = self
            .canonical_handle::<SharedFunctionInfo>(TestWithNativeContext::isolate(self).regexp_function().shared());
        let frame_state_outer = self.frame_state(shared, self.graph().start(), 1);
        let frame_state_inner = self.frame_state(shared, frame_state_outer, 1);
        let r = self.reduce(self.graph().new_node_with_4_nodes(
            self.javascript().create_arguments(CreateArgumentsType::UnmappedArguments),
            closure,
            context,
            frame_state_inner,
            effect,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-create-lowering-unittest.cc", c"r.Changed()", 118);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(JSStrictArgumentsObject::SIZE as f64));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(
                Matcher<Ptr<Node>>,
                t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_allocate(t_2, t_3, t_4));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_8 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_finish_region(t_7, t_8));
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
                    c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                    123,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_UNMAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_arguments_inlined_unmapped_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_UNMAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCreateLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSCreateArgumentsInlinedUnmapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 107)).0), get_type_id_js_create_lowering_test(), SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 107), SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest>(TestFactoryImpl::<JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest>::new_js_create_lowering_test_js_create_arguments_inlined_unmapped_test())).0).release().cast())
    };
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCreateLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_UNMAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCreateLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest),
    pub setup:
        unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_UNMAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTestVtable {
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
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest {
    pub base: JSCreateLoweringTest,
}

rt::derives!(JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest, base: JSCreateLoweringTest);

impl JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest {
    pub unsafe fn test_body(&self) {
        let closure = self.parameter_type(Type::any(), 0);
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let shared = self
            .canonical_handle::<SharedFunctionInfo>(TestWithNativeContext::isolate(self).regexp_function().shared());
        let frame_state_outer = self.frame_state(
            shared,
            self.graph().start(),
            shared.internal_formal_parameter_count_with_receiver() as i32,
        );
        let frame_state_inner =
            self.frame_state(shared, frame_state_outer, shared.internal_formal_parameter_count_with_receiver() as i32);
        let r = self.reduce(self.graph().new_node_with_4_nodes(
            self.javascript().create_arguments(CreateArgumentsType::RestParameter),
            closure,
            context,
            frame_state_inner,
            effect,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-create-lowering-unittest.cc", c"r.Changed()", 141);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(JSArray::HEADER_SIZE as f64));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(
                Matcher<Ptr<Node>>,
                t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_allocate(t_2, t_3, t_4));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_8 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_finish_region(t_7, t_8));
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
                    c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                    144,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_REST_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_arguments_inlined_rest_array_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_REST_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCreateLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSCreateArgumentsInlinedRestArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 126)).0), get_type_id_js_create_lowering_test(), SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 126), SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 126), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest>(TestFactoryImpl::<JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest>::new_js_create_lowering_test_js_create_arguments_inlined_rest_array_test())).0).release().cast())
    };
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCreateLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_REST_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCreateLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest),
    pub setup:
        unsafe fn(*mut JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_REST_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTestVtable {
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
// JSCreateFunctionContext

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest {
    pub base: JSCreateLoweringTest,
}

rt::derives!(JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest, base: JSCreateLoweringTest);

impl JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest {
    pub unsafe fn test_body(&self) {
        let context = self.parameter_type(Type::any(), 0);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_3_nodes(
            self.javascript().create_function_context(self.broker().empty_scope_info(), 8, ScopeType::FUNCTION_SCOPE),
            context,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-create-lowering-unittest.cc", c"r.Changed()", 158);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<f64>,
                t = <Matcher<f64>>::construct_from_value(
                    Context::size_for(8 + ContextField::MIN_CONTEXT_SLOTS as i32) as f64
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_begin_region(t_3));
            rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(control));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_allocate(t_2, t_4, t_8));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_9 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_finish_region(t_7, t_9));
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
                    c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                    163,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_FUNCTION_CONTEXT_VIA_INLINED_ALLOCATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_function_context_via_inlined_allocation_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_FUNCTION_CONTEXT_VIA_INLINED_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCreateLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSCreateFunctionContextViaInlinedAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_type_id_js_create_lowering_test(), SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 150), SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest>(TestFactoryImpl::<JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest>::new_js_create_lowering_test_js_create_function_context_via_inlined_allocation_test())).0).release().cast())
    };
}

impl JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCreateLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_JS_CREATE_FUNCTION_CONTEXT_VIA_INLINED_ALLOCATION_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSCreateFunctionContext
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCreateLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest),
    pub setup: unsafe fn(
        *mut JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_FUNCTION_CONTEXT_VIA_INLINED_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTestVtable {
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
// JSCreateWithContext

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateWithContextTest {
    pub base: JSCreateLoweringTest,
}

rt::derives!(JSCreateLoweringTestJSCreateWithContextTest, base: JSCreateLoweringTest);

impl JSCreateLoweringTestJSCreateWithContextTest {
    pub unsafe fn test_body(&self) {
        let scope_info = self.broker().empty_function_scope_info();
        let object = self.parameter_type(Type::receiver(), 0);
        let context = self.parameter_type(Type::any(), 0);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_4_nodes(
            self.javascript().create_with_context(scope_info),
            object,
            context,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-create-lowering-unittest.cc", c"r.Changed()", 178);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<f64>,
                t = <Matcher<f64>>::construct_from_value(Context::size_for(
                    ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32
                ) as f64)
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_begin_region(t_3));
            rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(control));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_allocate(t_2, t_4, t_8));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_9 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_finish_region(t_7, t_9));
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
                    c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                    184,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_WITH_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_with_context_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_WITH_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCreateLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSCreateWithContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_js_create_lowering_test(), SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 169), SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCreateLoweringTestJSCreateWithContextTest>(TestFactoryImpl::<JSCreateLoweringTestJSCreateWithContextTest>::new_js_create_lowering_test_js_create_with_context_test())).0).release().cast())
    };
}

impl JSCreateLoweringTestJSCreateWithContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCreateLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_JS_CREATE_WITH_CONTEXT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSCreateWithContext
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCreateLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateWithContextTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTestJSCreateWithContextTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTestJSCreateWithContextTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTestJSCreateWithContextTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTestJSCreateWithContextTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTestJSCreateWithContextTest),
    pub setup: unsafe fn(*mut JSCreateLoweringTestJSCreateWithContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_WITH_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTestJSCreateWithContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringTestJSCreateWithContextTestVtable {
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
// JSCreateCatchContext

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateCatchContextTest {
    pub base: JSCreateLoweringTest,
}

rt::derives!(JSCreateLoweringTestJSCreateCatchContextTest, base: JSCreateLoweringTest);

impl JSCreateLoweringTestJSCreateCatchContextTest {
    pub unsafe fn test_body(&self) {
        let scope_info = self.broker().empty_function_scope_info();
        let exception = self.parameter_type(Type::receiver(), 0);
        let context = self.parameter_type(Type::any(), 0);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_4_nodes(
            self.javascript().create_catch_context(scope_info),
            exception,
            context,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-create-lowering-unittest.cc", c"r.Changed()", 199);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<f64>,
                t = <Matcher<f64>>::construct_from_value(
                    Context::size_for(ContextField::MIN_CONTEXT_SLOTS as i32 + 1) as f64
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_begin_region(t_3));
            rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(control));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_allocate(t_2, t_4, t_8));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_9 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_finish_region(t_7, t_9));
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
                    c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(),
                    204,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_CATCH_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_catch_context_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_CATCH_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCreateLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSCreateCatchContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 190)).0), get_type_id_js_create_lowering_test(), SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 190), SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-create-lowering-unittest.cc".p(), 190), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCreateLoweringTestJSCreateCatchContextTest>(TestFactoryImpl::<JSCreateLoweringTestJSCreateCatchContextTest>::new_js_create_lowering_test_js_create_catch_context_test())).0).release().cast())
    };
}

impl JSCreateLoweringTestJSCreateCatchContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCreateLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CREATE_LOWERING_TEST_JS_CREATE_CATCH_CONTEXT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSCreateCatchContext
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCreateLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateCatchContextTestVtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTestJSCreateCatchContextTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTestJSCreateCatchContextTest),
    pub set_up: unsafe fn(*mut JSCreateLoweringTestJSCreateCatchContextTest),
    pub tear_down: unsafe fn(*mut JSCreateLoweringTestJSCreateCatchContextTest),
    pub test_body: unsafe fn(*mut JSCreateLoweringTestJSCreateCatchContextTest),
    pub setup: unsafe fn(*mut JSCreateLoweringTestJSCreateCatchContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_CATCH_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTestJSCreateCatchContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringTestJSCreateCatchContextTestVtable {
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
