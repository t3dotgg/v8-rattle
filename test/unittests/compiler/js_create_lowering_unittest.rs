// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-create-lowering-unittest.cc

use crate::lib::memory::{
    UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedMappedTest,
    UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest,
    UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest,
    UniquePtrJSCreateLoweringTestJSCreateCatchContextTest,
    UniquePtrJSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest,
    UniquePtrJSCreateLoweringTestJSCreateTest, UniquePtrJSCreateLoweringTestJSCreateWithContextTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{CreateArgumentsType, ScopeType};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reduction};
use crate::src::compiler::js_create_lowering::JSCreateLowering;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::{
    is_allocate, is_begin_region, is_finish_region, is_number_constant,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_js_create_lowering_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, __STATIC,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest {
    pub base: TypedGraphTest,
    pub javascript: JSOperatorBuilder,
    pub deps: CompilationDependencies,
}

impl JSCreateLoweringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedGraphTest::construct(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const JS_CREATE_LOWERING_TEST_VTABLE.0.0.slots as *const rt::Table;
        JSOperatorBuilder::construct(
            &raw mut (*this).javascript,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        CompilationDependencies::construct(
            &raw mut (*this).deps,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const JS_CREATE_LOWERING_TEST_VTABLE.0.0.slots as *const rt::Table;
        CompilationDependencies::destroy(&raw mut (*this).deps);
        TypedGraphTest::destroy(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            simplified =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ))
        );
        rt::object!(
            jsgraph = JSGraph::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                Self::javascript(this),
                simplified,
                machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest),
                GraphTest::broker(this as *mut GraphTest),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        let mut reducer = JSCreateLowering::new(
            graph_reducer as *mut AdvancedReducerEditor,
            jsgraph,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        JSCreateLowering::reduce(&raw mut reducer, node)
    }

    #[inline]
    pub unsafe fn frame_state(
        this: *mut Self,
        shared: Handle<SharedFunctionInfo>,
        outer_frame_state: *mut Node,
        parameter_count: i32,
    ) -> *mut Node {
        let state_values = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::state_values(GraphTest::common(this as *mut GraphTest), 0, SparseInputMask::dense()),
        );
        TFGraph::new_node_node_node_node_14(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::frame_state(
                GraphTest::common(this as *mut GraphTest),
                BytecodeOffset::none(),
                OutputFrameStateCombine::ignore(),
                CommonOperatorBuilder::create_frame_state_function_info(
                    GraphTest::common(this as *mut GraphTest),
                    FrameStateType::UnoptimizedFunction,
                    parameter_count as u16,
                    0,
                    0,
                    shared,
                    Handle::<BytecodeArray>::new(),
                ),
            ),
            state_values,
            state_values,
            state_values,
            GraphTest::number_constant(this as *mut GraphTest, 0.0),
            GraphTest::undefined_constant(this as *mut GraphTest),
            outer_frame_state,
        )
    }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript }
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
        type_info: std::ptr::null(),
        slots: JSCreateLoweringTestVtable {
            destroy: JSCreateLoweringTest::destroy,
            delete: |p0| unsafe {
                JSCreateLoweringTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// JSCreate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateTest {
    pub base: JSCreateLoweringTest,
}

impl JSCreateLoweringTestJSCreateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = GraphTest::canonical_handle::<JSFunction>(
            this as *mut GraphTest,
            Isolate::object_function(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            ))
            .deref(),
        );
        let target = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::heap_constant(
                GraphTest::common(this as *mut GraphTest),
                &Handle::<HeapObject>::from_handle::<JSFunction>(function),
            ),
        );
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::new_node_node_node_node_14(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::create(JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest)),
                target,
                target,
                context,
                GraphTest::empty_frame_state(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_finish_region(
                        t_6.p(),
                        {
                            is_allocate(
                                t_7.p(),
                                {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(
                                            t.p(),
                                            Map::instance_size(
                                                JSFunction::initial_map(function.arrow().arrow()).arrow(),
                                            ) as f64,
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                {
                                    is_begin_region(t_4.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t_3.p(), effect);
                                        t_3.live()
                                    });
                                    t_4.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_8.p(), control);
                                    t_8.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_9.p(),
                                __STATIC.p(),
                            );
                            t_9.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        82,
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
        rt::temp!(t_4, UniquePtrJSCreateLoweringTestJSCreateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSCreate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrJSCreateLoweringTestJSCreateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCreateLoweringTestJSCreateTest>>(TestFactoryImplVtable::<JSCreateLoweringTestJSCreateTest>::new_js_create_lowering_test_js_create_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTestJSCreateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCreateLoweringTest::construct(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CREATE_LOWERING_TEST_JS_CREATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSCreate
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCreateLoweringTest::destroy(this as *mut JSCreateLoweringTest); }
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
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTestJSCreateTestVtable {
        destroy: JSCreateLoweringTestJSCreateTest::destroy,
        delete: |p0| unsafe {
            JSCreateLoweringTestJSCreateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCreateLoweringTestJSCreateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSCreateArguments

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest {
    pub base: JSCreateLoweringTest,
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let closure = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let shared = GraphTest::canonical_handle::<SharedFunctionInfo>(
            this as *mut GraphTest,
            JSFunction::shared(
                Isolate::regexp_function(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ))
                .arrow()
                .arrow(),
            ),
        );
        let frame_state_outer = JSCreateLoweringTest::frame_state(
            this as *mut JSCreateLoweringTest,
            shared,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            1,
        );
        let frame_state_inner =
            JSCreateLoweringTest::frame_state(this as *mut JSCreateLoweringTest, shared, frame_state_outer, 1);
        let r = JSCreateLoweringTest::reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::new_node_node_node_node_16(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::create_arguments(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    CreateArgumentsType::MappedArguments,
                ),
                closure,
                context,
                frame_state_inner,
                effect,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_finish_region(
                        t_6.p(),
                        {
                            is_allocate(
                                t_7.p(),
                                {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(
                                            t.p(),
                                            JSSloppyArgumentsObject::SIZE as f64,
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_m::<
                                        *const AnythingMatcher,
                                        *const AnythingMatcher,
                                        (),
                                    >(t_3.p(), __STATIC.p());
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_m::<
                                        *const AnythingMatcher,
                                        *const AnythingMatcher,
                                        (),
                                    >(t_4.p(), __STATIC.p());
                                    t_4.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_8.p(),
                                __STATIC.p(),
                            );
                            t_8.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_MAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_arguments_inlined_mapped_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_MAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedMappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSCreateArgumentsInlinedMapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedMappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest>>(TestFactoryImplVtable::<JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest>::new_js_create_lowering_test_js_create_arguments_inlined_mapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCreateLoweringTest::construct(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_MAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSCreateArguments
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCreateLoweringTest::destroy(this as *mut JSCreateLoweringTest); }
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
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTestJSCreateArgumentsInlinedMappedTestVtable {
        destroy: JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest::destroy,
        delete: |p0| unsafe {
            JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCreateLoweringTestJSCreateArgumentsInlinedMappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest {
    pub base: JSCreateLoweringTest,
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let closure = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let shared = GraphTest::canonical_handle::<SharedFunctionInfo>(
            this as *mut GraphTest,
            JSFunction::shared(
                Isolate::regexp_function(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ))
                .arrow()
                .arrow(),
            ),
        );
        let frame_state_outer = JSCreateLoweringTest::frame_state(
            this as *mut JSCreateLoweringTest,
            shared,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            1,
        );
        let frame_state_inner =
            JSCreateLoweringTest::frame_state(this as *mut JSCreateLoweringTest, shared, frame_state_outer, 1);
        let r = JSCreateLoweringTest::reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::new_node_node_node_node_16(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::create_arguments(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    CreateArgumentsType::UnmappedArguments,
                ),
                closure,
                context,
                frame_state_inner,
                effect,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_finish_region(
                        t_6.p(),
                        {
                            is_allocate(
                                t_7.p(),
                                {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(
                                            t.p(),
                                            JSStrictArgumentsObject::SIZE as f64,
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_m::<
                                        *const AnythingMatcher,
                                        *const AnythingMatcher,
                                        (),
                                    >(t_3.p(), __STATIC.p());
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_m::<
                                        *const AnythingMatcher,
                                        *const AnythingMatcher,
                                        (),
                                    >(t_4.p(), __STATIC.p());
                                    t_4.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_8.p(),
                                __STATIC.p(),
                            );
                            t_8.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_UNMAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_arguments_inlined_unmapped_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_UNMAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSCreateArgumentsInlinedUnmapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest>>(TestFactoryImplVtable::<JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest>::new_js_create_lowering_test_js_create_arguments_inlined_unmapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCreateLoweringTest::construct(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_UNMAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCreateLoweringTest::destroy(this as *mut JSCreateLoweringTest); }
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
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTestVtable {
        destroy: JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest::destroy,
        delete: |p0| unsafe {
            JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCreateLoweringTestJSCreateArgumentsInlinedUnmappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest {
    pub base: JSCreateLoweringTest,
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let closure = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let shared = GraphTest::canonical_handle::<SharedFunctionInfo>(
            this as *mut GraphTest,
            JSFunction::shared(
                Isolate::regexp_function(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ))
                .arrow()
                .arrow(),
            ),
        );
        let frame_state_outer = JSCreateLoweringTest::frame_state(
            this as *mut JSCreateLoweringTest,
            shared,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            SharedFunctionInfo::internal_formal_parameter_count_with_receiver(shared.arrow().arrow()) as i32,
        );
        let frame_state_inner = JSCreateLoweringTest::frame_state(
            this as *mut JSCreateLoweringTest,
            shared,
            frame_state_outer,
            SharedFunctionInfo::internal_formal_parameter_count_with_receiver(shared.arrow().arrow()) as i32,
        );
        let r = JSCreateLoweringTest::reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::new_node_node_node_node_16(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::create_arguments(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    CreateArgumentsType::RestParameter,
                ),
                closure,
                context,
                frame_state_inner,
                effect,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_finish_region(
                        t_6.p(),
                        {
                            is_allocate(
                                t_7.p(),
                                {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(t.p(), JSArray::HEADER_SIZE as f64);
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_m::<
                                        *const AnythingMatcher,
                                        *const AnythingMatcher,
                                        (),
                                    >(t_3.p(), __STATIC.p());
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_m::<
                                        *const AnythingMatcher,
                                        *const AnythingMatcher,
                                        (),
                                    >(t_4.p(), __STATIC.p());
                                    t_4.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_8.p(),
                                __STATIC.p(),
                            );
                            t_8.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_REST_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_arguments_inlined_rest_array_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_REST_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSCreateArgumentsInlinedRestArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrJSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest>,
                >(TestFactoryImplVtable::<
                    JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest,
                >::new_js_create_lowering_test_js_create_arguments_inlined_rest_array_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCreateLoweringTest::construct(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CREATE_LOWERING_TEST_JS_CREATE_ARGUMENTS_INLINED_REST_ARRAY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCreateLoweringTest::destroy(this as *mut JSCreateLoweringTest); }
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
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTestVtable {
        destroy: JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest::destroy,
        delete: |p0| unsafe {
            JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCreateLoweringTestJSCreateArgumentsInlinedRestArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSCreateFunctionContext

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest {
    pub base: JSCreateLoweringTest,
}

impl JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::create_function_context(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    JSHeapBroker::empty_scope_info(GraphTest::broker(this as *mut GraphTest)),
                    8,
                    ScopeType::FUNCTION_SCOPE,
                ),
                context,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        158,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_finish_region(
                        t_6.p(),
                        {
                            is_allocate(
                                t_7.p(),
                                {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(
                                            t.p(),
                                            Context::size_for(8 + ContextField::MIN_CONTEXT_SLOTS as i32) as f64,
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                {
                                    is_begin_region(t_4.p(), {
                                        <Matcher<*mut Node>>::construct_from_m::<
                                            *const AnythingMatcher,
                                            *const AnythingMatcher,
                                            (),
                                        >(t_3.p(), __STATIC.p());
                                        t_3.live()
                                    });
                                    t_4.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_8.p(), control);
                                    t_8.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_9.p(),
                                __STATIC.p(),
                            );
                            t_9.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_FUNCTION_CONTEXT_VIA_INLINED_ALLOCATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_function_context_via_inlined_allocation_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_FUNCTION_CONTEXT_VIA_INLINED_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSCreateFunctionContextViaInlinedAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrJSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest>>(TestFactoryImplVtable::<JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest>::new_js_create_lowering_test_js_create_function_context_via_inlined_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCreateLoweringTest::construct(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CREATE_LOWERING_TEST_JS_CREATE_FUNCTION_CONTEXT_VIA_INLINED_ALLOCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSCreateFunctionContext
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCreateLoweringTest::destroy(this as *mut JSCreateLoweringTest); }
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
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTestVtable {
        destroy: JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest::destroy,
        delete: |p0| unsafe {
            JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCreateLoweringTestJSCreateFunctionContextViaInlinedAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSCreateWithContext

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateWithContextTest {
    pub base: JSCreateLoweringTest,
}

impl JSCreateLoweringTestJSCreateWithContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let scope_info = JSHeapBroker::empty_function_scope_info(GraphTest::broker(this as *mut GraphTest));
        let object = GraphTest::parameter_type(this as *mut GraphTest, Type::receiver(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::new_node_node_node_node_16(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::create_with_context(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    scope_info,
                ),
                object,
                context,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        178,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_finish_region(
                        t_6.p(),
                        {
                            is_allocate(
                                t_7.p(),
                                {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(
                                            t.p(),
                                            Context::size_for(ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32) as f64,
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                {
                                    is_begin_region(t_4.p(), {
                                        <Matcher<*mut Node>>::construct_from_m::<
                                            *const AnythingMatcher,
                                            *const AnythingMatcher,
                                            (),
                                        >(t_3.p(), __STATIC.p());
                                        t_3.live()
                                    });
                                    t_4.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_8.p(), control);
                                    t_8.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_9.p(),
                                __STATIC.p(),
                            );
                            t_9.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_WITH_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_with_context_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_WITH_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCreateLoweringTestJSCreateWithContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSCreateWithContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                169,
            ),
            UniquePtrJSCreateLoweringTestJSCreateWithContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCreateLoweringTestJSCreateWithContextTest>>(TestFactoryImplVtable::<JSCreateLoweringTestJSCreateWithContextTest>::new_js_create_lowering_test_js_create_with_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTestJSCreateWithContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCreateLoweringTest::construct(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CREATE_LOWERING_TEST_JS_CREATE_WITH_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSCreateWithContext
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCreateLoweringTest::destroy(this as *mut JSCreateLoweringTest); }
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
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTestJSCreateWithContextTestVtable {
        destroy: JSCreateLoweringTestJSCreateWithContextTest::destroy,
        delete: |p0| unsafe {
            JSCreateLoweringTestJSCreateWithContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCreateLoweringTestJSCreateWithContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSCreateCatchContext

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTestJSCreateCatchContextTest {
    pub base: JSCreateLoweringTest,
}

impl JSCreateLoweringTestJSCreateCatchContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let scope_info = JSHeapBroker::empty_function_scope_info(GraphTest::broker(this as *mut GraphTest));
        let exception = GraphTest::parameter_type(this as *mut GraphTest, Type::receiver(), 0);
        let context = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::new_node_node_node_node_16(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::create_catch_context(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    scope_info,
                ),
                exception,
                context,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        199,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_finish_region(
                        t_6.p(),
                        {
                            is_allocate(
                                t_7.p(),
                                {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(
                                            t.p(),
                                            Context::size_for(ContextField::MIN_CONTEXT_SLOTS as i32 + 1) as f64,
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                {
                                    is_begin_region(t_4.p(), {
                                        <Matcher<*mut Node>>::construct_from_m::<
                                            *const AnythingMatcher,
                                            *const AnythingMatcher,
                                            (),
                                        >(t_3.p(), __STATIC.p());
                                        t_3.live()
                                    });
                                    t_4.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_8.p(), control);
                                    t_8.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                                t_9.p(),
                                __STATIC.p(),
                            );
                            t_9.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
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
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CREATE_LOWERING_TEST_JS_CREATE_CATCH_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_create_lowering_test_js_create_catch_context_test_test_info() {
    *JS_CREATE_LOWERING_TEST_JS_CREATE_CATCH_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCreateLoweringTestJSCreateCatchContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSCreateCatchContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            get_type_id_js_create_lowering_test(),
            SuiteApiResolver::<JSCreateLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<JSCreateLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                190,
            ),
            UniquePtrJSCreateLoweringTestJSCreateCatchContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCreateLoweringTestJSCreateCatchContextTest>>(TestFactoryImplVtable::<JSCreateLoweringTestJSCreateCatchContextTest>::new_js_create_lowering_test_js_create_catch_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTestJSCreateCatchContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCreateLoweringTest::construct(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CREATE_LOWERING_TEST_JS_CREATE_CATCH_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSCreateCatchContext
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCreateLoweringTest::destroy(this as *mut JSCreateLoweringTest); }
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
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTestJSCreateCatchContextTestVtable {
        destroy: JSCreateLoweringTestJSCreateCatchContextTest::destroy,
        delete: |p0| unsafe {
            JSCreateLoweringTestJSCreateCatchContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCreateLoweringTestJSCreateCatchContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
