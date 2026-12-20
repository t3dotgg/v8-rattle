// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-call-reducer-unittest.cc

use crate::lib::ctype::toupper;
use crate::lib::memory::{
    UniquePtrJSCallReducerTestConstructForwardAllArgsWithDeadParametersTest,
    UniquePtrJSCallReducerTestGlobalIsFiniteWithNumberTest, UniquePtrJSCallReducerTestGlobalIsNaNTest,
    UniquePtrJSCallReducerTestMathBinaryWithNumberTest, UniquePtrJSCallReducerTestMathClz32WithUnsigned32NoArgTest,
    UniquePtrJSCallReducerTestMathClz32WithUnsigned32Test, UniquePtrJSCallReducerTestMathImulWithUnsigned32Test,
    UniquePtrJSCallReducerTestMathMaxWithNoArgumentsTest, UniquePtrJSCallReducerTestMathMaxWithNumberTest,
    UniquePtrJSCallReducerTestMathMaxWithTwoArgumentsTest, UniquePtrJSCallReducerTestMathMinWithNoArgumentsTest,
    UniquePtrJSCallReducerTestMathMinWithNumberTest, UniquePtrJSCallReducerTestMathMinWithTwoArgumentsTest,
    UniquePtrJSCallReducerTestMathUnaryWithNumberTest, UniquePtrJSCallReducerTestNumberIsFiniteTest,
    UniquePtrJSCallReducerTestNumberIsIntegerWithNumberTest, UniquePtrJSCallReducerTestNumberIsNaNWithNumberTest,
    UniquePtrJSCallReducerTestNumberIsSafeIntegerWithIntegral32Test, UniquePtrJSCallReducerTestNumberParseIntTest,
    UniquePtrJSCallReducerTestPromiseConstructorBasicTest, UniquePtrJSCallReducerTestPromiseConstructorNoArgsTest,
    UniquePtrJSCallReducerTestPromiseConstructorSubclassTest, UniquePtrJSCallReducerTestPromiseConstructorWithHookTest,
    UniquePtrJSCallReducerTestStringFromSingleCharCodeWithNumberTest,
    UniquePtrJSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, add_move_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{AllocationType, ConvertReceiverMode, SpeculationMode};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::CallFeedbackRelation;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reduction};
use crate::src::compiler::js_call_reducer::{JSCallReducer, JSCallReducerFlag};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::{CallFrequency, JSCallOrConstructNode, JSOperatorBuilder};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::string::add_string_move;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::{
    is_js_parse_int, is_number_clz32, is_number_constant, is_number_is_finite, is_number_is_nan, is_number_max,
    is_number_min, is_number_to_uint32, is_object_is_finite_number, is_object_is_integer, is_object_is_nan,
    is_object_is_safe_integer, is_speculative_to_number, is_string_from_single_char_code,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_js_call_reducer_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
    make_predicate_formatter_from_matcher_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct JSCallReducerTest {
    pub base: TypedGraphTest,
    pub javascript: JSOperatorBuilder,
    pub deps: CompilationDependencies,
}

impl JSCallReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedGraphTest::construct(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const JS_CALL_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        *(this as *mut *const rt::Table) = &raw const JS_CALL_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            reducer = JSCallReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                jsgraph,
                GraphTest::broker(this as *mut GraphTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                <Flags<JSCallReducerFlag, u32>>::from_flag_js_call_reducer_flag(JSCallReducerFlag::NoFlags)
            )
        );
        JSCallReducer::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript }

    #[inline]
    pub unsafe fn global_function(this: *mut Self, name: *const i8) -> *mut Node {
        let f = cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Object::get_property_isolate(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_global_object(Isolate::global_object(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                )),
                DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )) as *mut FactoryBase<Factory>,
                    name,
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        );
        GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle_handle::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn math_function(this: *mut Self, name: *const basic_string<i8>) -> *mut Node {
        let m = DirectHandle::<UnionHeapNumberBigInt>::from_handle(cast::<
            Handle<Object>,
            Handle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(
            JSReceiver::get_property(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                DirectHandle::<JSReceiver>::from_handle_js_global_object(Isolate::global_object(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                )),
                DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )) as *mut FactoryBase<Factory>,
                    c"Math".as_ptr(),
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        ));
        let f = cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Object::get_property_isolate(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                m,
                DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::c_str(name),
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        );
        GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle_handle::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn string_function(this: *mut Self, name: *const i8) -> *mut Node {
        let m = DirectHandle::<UnionHeapNumberBigInt>::from_handle(cast::<
            Handle<Object>,
            Handle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(
            JSReceiver::get_property(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                DirectHandle::<JSReceiver>::from_handle_js_global_object(Isolate::global_object(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                )),
                DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )) as *mut FactoryBase<Factory>,
                    c"String".as_ptr(),
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        ));
        let f = cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Object::get_property_isolate(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                m,
                DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )) as *mut FactoryBase<Factory>,
                    name,
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        );
        GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle_handle::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn number_function(this: *mut Self, name: *const i8) -> *mut Node {
        let m = DirectHandle::<UnionHeapNumberBigInt>::from_handle(cast::<
            Handle<Object>,
            Handle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(
            JSReceiver::get_property(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                DirectHandle::<JSReceiver>::from_handle_js_global_object(Isolate::global_object(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                )),
                DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )) as *mut FactoryBase<Factory>,
                    c"Number".as_ptr(),
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        ));
        let f = cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Object::get_property_isolate(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                m,
                DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )) as *mut FactoryBase<Factory>,
                    name,
                    AllocationType::Young,
                )),
            )
            .to_handle_checked(),
        );
        GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle_handle::<JSFunction>(
                this as *mut GraphTest,
                f,
            )),
        )
    }

    #[inline]
    pub unsafe fn op_name_for(ret: *mut basic_string<i8>, this: *mut Self, fnc: *const i8) {
        rt::object!(
            basic_string<i8>,
            string_fnc = <basic_string<i8>>::construct_with_s(fnc, rt::zeroed!(allocator<i8>))
        );
        let initial = toupper(*fnc.add(0) as i32) as i8;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_string_move(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Number".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                initial,
            );
            add_move_move(ret, t_2.live(), {
                <basic_string<i8>>::substr(t_3.p(), string_fnc, 1, usize::MAX);
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, arity: i32) -> *const Operator {
        rt::local!(
            spec_ = FeedbackVectorSpec::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        FeedbackVectorSpec::add_call_ic_slot(spec_);
        let vector = FeedbackVector::new_for_testing(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            spec_,
        );
        rt::local!(feedback = FeedbackSource::construct(vector, FeedbackSlot::with_id(0)));
        JSOperatorBuilder::call(
            Self::javascript(this),
            JSCallOrConstructNode::arity_for_argc(arity) as usize,
            &CallFrequency::new(),
            feedback,
            ConvertReceiverMode::Any,
            SpeculationMode::AllowSpeculation,
            CallFeedbackRelation::Target,
        )
    }

    #[inline]
    pub unsafe fn dummy_frame_state(this: *mut Self) -> *mut Node {
        let function_info = CommonOperatorBuilder::create_frame_state_function_info(
            GraphTest::common(this as *mut GraphTest),
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        TFGraph::new_node_node_node_node_14(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::frame_state(
                GraphTest::common(this as *mut GraphTest),
                BytecodeOffset::new(42),
                OutputFrameStateCombine::ignore(),
                function_info,
            ),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTest),
    pub delete: unsafe fn(*mut JSCallReducerTest),
    pub set_up: unsafe fn(*mut JSCallReducerTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTest),
    pub test_body: unsafe fn(*mut JSCallReducerTest),
    pub setup: unsafe fn(*mut JSCallReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<JSCallReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallReducerTestVtable {
            destroy: JSCallReducerTest::destroy,
            delete: |p0| unsafe {
                JSCallReducerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorNoArgsTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestPromiseConstructorNoArgsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let promise = GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let construct = TFGraph::new_node_node_node_node_13(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::construct_u32(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::arity_for_argc(0) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            promise,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, construct);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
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
        rt::temp!(t_4, UniquePtrJSCallReducerTestPromiseConstructorNoArgsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PromiseConstructorNoArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrJSCallReducerTestPromiseConstructorNoArgsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestPromiseConstructorNoArgsTest>>(TestFactoryImplVtable::<JSCallReducerTestPromiseConstructorNoArgsTest>::new_js_call_reducer_test_promise_constructor_no_args_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestPromiseConstructorNoArgsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_NO_ARGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorNoArgsTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestPromiseConstructorNoArgsTest),
    pub delete: unsafe fn(*mut JSCallReducerTestPromiseConstructorNoArgsTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestPromiseConstructorNoArgsTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestPromiseConstructorNoArgsTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestPromiseConstructorNoArgsTest),
    pub setup: unsafe fn(*mut JSCallReducerTestPromiseConstructorNoArgsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_NO_ARGS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestPromiseConstructorNoArgsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestPromiseConstructorNoArgsTestVtable {
        destroy: JSCallReducerTestPromiseConstructorNoArgsTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestPromiseConstructorNoArgsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestPromiseConstructorNoArgsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorSubclassTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestPromiseConstructorSubclassTest {
    pub unsafe fn test_body(this: *mut Self) {
        let promise = GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
            )),
        );
        let new_target = GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle::<JSFunction>(
                this as *mut GraphTest,
                Context::array_function(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let executor = GraphTest::undefined_constant(this as *mut GraphTest);
        let construct = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::construct_u32(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::arity_for_argc(1) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            new_target,
            executor,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, construct);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        165,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_SUBCLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_promise_constructor_subclass_test_test_info() {
    *JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_SUBCLASS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestPromiseConstructorSubclassTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PromiseConstructorSubclass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrJSCallReducerTestPromiseConstructorSubclassTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestPromiseConstructorSubclassTest>>(TestFactoryImplVtable::<JSCallReducerTestPromiseConstructorSubclassTest>::new_js_call_reducer_test_promise_constructor_subclass_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestPromiseConstructorSubclassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_SUBCLASS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorSubclassTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestPromiseConstructorSubclassTest),
    pub delete: unsafe fn(*mut JSCallReducerTestPromiseConstructorSubclassTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestPromiseConstructorSubclassTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestPromiseConstructorSubclassTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestPromiseConstructorSubclassTest),
    pub setup: unsafe fn(*mut JSCallReducerTestPromiseConstructorSubclassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_SUBCLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestPromiseConstructorSubclassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestPromiseConstructorSubclassTestVtable {
        destroy: JSCallReducerTestPromiseConstructorSubclassTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestPromiseConstructorSubclassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestPromiseConstructorSubclassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorBasicTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestPromiseConstructorBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let promise = GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let executor = GraphTest::undefined_constant(this as *mut GraphTest);
        let construct = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::construct_u32(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::arity_for_argc(1) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            promise,
            executor,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, construct);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        183,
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
    }
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_promise_constructor_basic_test_test_info() {
    *JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_BASIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestPromiseConstructorBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PromiseConstructorBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrJSCallReducerTestPromiseConstructorBasicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestPromiseConstructorBasicTest>>(TestFactoryImplVtable::<JSCallReducerTestPromiseConstructorBasicTest>::new_js_call_reducer_test_promise_constructor_basic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestPromiseConstructorBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorBasicTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestPromiseConstructorBasicTest),
    pub delete: unsafe fn(*mut JSCallReducerTestPromiseConstructorBasicTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestPromiseConstructorBasicTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestPromiseConstructorBasicTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestPromiseConstructorBasicTest),
    pub setup: unsafe fn(*mut JSCallReducerTestPromiseConstructorBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestPromiseConstructorBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestPromiseConstructorBasicTestVtable {
        destroy: JSCallReducerTestPromiseConstructorBasicTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestPromiseConstructorBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestPromiseConstructorBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Exactly the same as PromiseConstructorBasic which expects a reduction,
/// except that we invalidate the protector cell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorWithHookTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestPromiseConstructorWithHookTest {
    pub unsafe fn test_body(this: *mut Self) {
        let promise = GraphTest::heap_constant_no_hole(
            this as *mut GraphTest,
            &Handle::<HeapObject>::from_handle::<JSFunction>(GraphTest::canonical_handle::<JSFunction>(
                this as *mut GraphTest,
                Context::promise_function(
                    WithInternalIsolateMixinTestWithContext::native_context(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const Context,
                ),
            )),
        );
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let executor = GraphTest::undefined_constant(this as *mut GraphTest);
        let construct = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::construct_u32(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                JSCallOrConstructNode::arity_for_argc(1) as u32,
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            promise,
            promise,
            executor,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        Protectors::invalidate_promise_hook(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        ));
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, construct);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_WITH_HOOK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_promise_constructor_with_hook_test_test_info() {
    *JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_WITH_HOOK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestPromiseConstructorWithHookTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PromiseConstructorWithHook".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrJSCallReducerTestPromiseConstructorWithHookTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestPromiseConstructorWithHookTest>>(TestFactoryImplVtable::<JSCallReducerTestPromiseConstructorWithHookTest>::new_js_call_reducer_test_promise_constructor_with_hook_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestPromiseConstructorWithHookTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_WITH_HOOK_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Exactly the same as PromiseConstructorBasic which expects a reduction,
        // except that we invalidate the protector cell.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorWithHookTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestPromiseConstructorWithHookTest),
    pub delete: unsafe fn(*mut JSCallReducerTestPromiseConstructorWithHookTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestPromiseConstructorWithHookTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestPromiseConstructorWithHookTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestPromiseConstructorWithHookTest),
    pub setup: unsafe fn(*mut JSCallReducerTestPromiseConstructorWithHookTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_WITH_HOOK_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestPromiseConstructorWithHookTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestPromiseConstructorWithHookTestVtable {
        destroy: JSCallReducerTestPromiseConstructorWithHookTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestPromiseConstructorWithHookTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestPromiseConstructorWithHookTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Math unaries

pub static MATH_UNARIES: rt::Global<[*const i8; 26]> = rt::Global::new([
    c"abs".as_ptr(),
    c"acos".as_ptr(),
    c"acosh".as_ptr(),
    c"asin".as_ptr(),
    c"asinh".as_ptr(),
    c"atan".as_ptr(),
    c"cbrt".as_ptr(),
    c"ceil".as_ptr(),
    c"cos".as_ptr(),
    c"cosh".as_ptr(),
    c"exp".as_ptr(),
    c"expm1".as_ptr(),
    c"floor".as_ptr(),
    c"fround".as_ptr(),
    c"log".as_ptr(),
    c"log1p".as_ptr(),
    c"log10".as_ptr(),
    c"log2".as_ptr(),
    c"round".as_ptr(),
    c"sign".as_ptr(),
    c"sin".as_ptr(),
    c"sinh".as_ptr(),
    c"sqrt".as_ptr(),
    c"tan".as_ptr(),
    c"tanh".as_ptr(),
    c"trunc".as_ptr(),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathUnaryWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathUnaryWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        for fnc in rt::values_in(MATH_UNARIES.p()) {
            let mut fnc_done = false;
            while !fnc_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            223,
                            Message::shl_i8_const(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<4>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"fnc\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                fnc,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !fnc_done {
                        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let context = GraphTest::undefined_constant(this as *mut GraphTest);
                        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
                        let jsfunction: *mut Node = {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(t.p(), fnc, rt::zeroed!(allocator<i8>));
                            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
                        };
                        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
                        let call = TFGraph::new_node_node_node_node_12(
                            GraphTest::graph(this as *mut GraphTest),
                            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
                            jsfunction,
                            GraphTest::undefined_constant(this as *mut GraphTest),
                            p0,
                            feedback,
                            context,
                            frame_state,
                            effect,
                            control,
                        );
                        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc"
                                                .as_ptr(),
                                            __size: 57,
                                            _of: std::marker::PhantomData,
                                        },
                                        235,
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
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, PredicateFormatterFromMatcher<basic_string<i8>>);
                                rt::temp!(t_3, basic_string<i8>);
                                make_predicate_formatter_from_matcher_3::<basic_string<i8>>(t_2.p(), {
                                    JSCallReducerTest::op_name_for(t.p(), this as *mut JSCallReducerTest, fnc);
                                    t.live()
                                });
                                PredicateFormatterFromMatcher::<basic_string<i8>>::call_string::<true>(
                                    &raw mut gtest_ar,
                                    t_2.live(),
                                    c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".as_ptr(),
                                    {
                                        <basic_string<i8>>::construct_with_s(
                                            t_3.p(),
                                            IrOpcode::mnemonic(Node::opcode(r.replacement())),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_3.live()
                                    },
                                );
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
                                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                                        237,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        fnc_done = true;
                    }
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_UNARY_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_unary_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_UNARY_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathUnaryWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathUnaryWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                222,
            ),
            UniquePtrJSCallReducerTestMathUnaryWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathUnaryWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestMathUnaryWithNumberTest>::new_js_call_reducer_test_math_unary_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathUnaryWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_UNARY_WITH_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathUnaryWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathUnaryWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathUnaryWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathUnaryWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathUnaryWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathUnaryWithNumberTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathUnaryWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_UNARY_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathUnaryWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathUnaryWithNumberTestVtable {
        destroy: JSCallReducerTestMathUnaryWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathUnaryWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathUnaryWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Math binaries

pub static MATH_BINARIES: rt::Global<[*const i8; 2]> = rt::Global::new([c"atan2".as_ptr(), c"pow".as_ptr()]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathBinaryWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathBinaryWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        for fnc in rt::values_in(MATH_BINARIES.p()) {
            let mut fnc_done = false;
            while !fnc_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            251,
                            Message::shl_i8_const(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<4>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"fnc\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                fnc,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !fnc_done {
                        let jsfunction: *mut Node = {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(t.p(), fnc, rt::zeroed!(allocator<i8>));
                            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
                        };
                        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let context = GraphTest::undefined_constant(this as *mut GraphTest);
                        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
                        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                        let p1 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
                        let call = TFGraph::new_node_node_node_node_11(
                            GraphTest::graph(this as *mut GraphTest),
                            JSCallReducerTest::call(this as *mut JSCallReducerTest, 2),
                            jsfunction,
                            GraphTest::undefined_constant(this as *mut GraphTest),
                            p0,
                            p1,
                            feedback,
                            context,
                            frame_state,
                            effect,
                            control,
                        );
                        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc"
                                                .as_ptr(),
                                            __size: 57,
                                            _of: std::marker::PhantomData,
                                        },
                                        266,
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
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, PredicateFormatterFromMatcher<basic_string<i8>>);
                                rt::temp!(t_3, basic_string<i8>);
                                make_predicate_formatter_from_matcher_3::<basic_string<i8>>(t_2.p(), {
                                    JSCallReducerTest::op_name_for(t.p(), this as *mut JSCallReducerTest, fnc);
                                    t.live()
                                });
                                PredicateFormatterFromMatcher::<basic_string<i8>>::call_string::<true>(
                                    &raw mut gtest_ar,
                                    t_2.live(),
                                    c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".as_ptr(),
                                    {
                                        <basic_string<i8>>::construct_with_s(
                                            t_3.p(),
                                            IrOpcode::mnemonic(Node::opcode(r.replacement())),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_3.live()
                                    },
                                );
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
                                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                                        268,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        fnc_done = true;
                    }
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_BINARY_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_binary_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_BINARY_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathBinaryWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathBinaryWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                250,
            ),
            UniquePtrJSCallReducerTestMathBinaryWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathBinaryWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestMathBinaryWithNumberTest>::new_js_call_reducer_test_math_binary_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathBinaryWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_BINARY_WITH_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathBinaryWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathBinaryWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathBinaryWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathBinaryWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathBinaryWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathBinaryWithNumberTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathBinaryWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_BINARY_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathBinaryWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathBinaryWithNumberTestVtable {
        destroy: JSCallReducerTestMathBinaryWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathBinaryWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathBinaryWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Math.clz32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathClz32WithUnsigned32Test {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathClz32WithUnsigned32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"clz32".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        289,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_number_clz32(t_4.p(), {
                        is_number_to_uint32(t_3.p(), {
                            is_speculative_to_number(t_2.p(), {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    });
                    t_4.live()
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_clz32_with_unsigned32_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathClz32WithUnsigned32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathClz32WithUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                275,
            ),
            UniquePtrJSCallReducerTestMathClz32WithUnsigned32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathClz32WithUnsigned32Test>>(TestFactoryImplVtable::<JSCallReducerTestMathClz32WithUnsigned32Test>::new_js_call_reducer_test_math_clz32_with_unsigned32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathClz32WithUnsigned32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.clz32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathClz32WithUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32Test),
    pub delete: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32Test),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32Test),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32Test),
    pub setup: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathClz32WithUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathClz32WithUnsigned32TestVtable {
        destroy: JSCallReducerTestMathClz32WithUnsigned32Test::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathClz32WithUnsigned32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathClz32WithUnsigned32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathClz32WithUnsigned32NoArgTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathClz32WithUnsigned32NoArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"clz32".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_13(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 0),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        307,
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
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_number_constant(t_2.p(), {
                        <Matcher<f64>>::construct_from_value(t.p(), 32.0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_NO_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_clz32_with_unsigned32_no_arg_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_NO_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathClz32WithUnsigned32NoArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathClz32WithUnsigned32NoArg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrJSCallReducerTestMathClz32WithUnsigned32NoArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathClz32WithUnsigned32NoArgTest>>(TestFactoryImplVtable::<JSCallReducerTestMathClz32WithUnsigned32NoArgTest>::new_js_call_reducer_test_math_clz32_with_unsigned32_no_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathClz32WithUnsigned32NoArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_NO_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathClz32WithUnsigned32NoArgTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32NoArgTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32NoArgTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32NoArgTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32NoArgTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32NoArgTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathClz32WithUnsigned32NoArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_NO_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathClz32WithUnsigned32NoArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathClz32WithUnsigned32NoArgTestVtable {
        destroy: JSCallReducerTestMathClz32WithUnsigned32NoArgTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathClz32WithUnsigned32NoArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathClz32WithUnsigned32NoArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Math.imul

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathImulWithUnsigned32Test {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathImulWithUnsigned32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"imul".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 0);
        let p1 = GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned32(), 1);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_11(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 2),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        329,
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
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<basic_string<i8>>);
                rt::temp!(t_3, basic_string<i8>);
                make_predicate_formatter_from_matcher_3::<basic_string<i8>>(t_2.p(), {
                    JSCallReducerTest::op_name_for(t.p(), this as *mut JSCallReducerTest, c"imul".as_ptr());
                    t.live()
                });
                PredicateFormatterFromMatcher::<basic_string<i8>>::call_string::<true>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".as_ptr(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            IrOpcode::mnemonic(Node::opcode(r.replacement())),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                );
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_IMUL_WITH_UNSIGNED32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_imul_with_unsigned32_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_IMUL_WITH_UNSIGNED32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathImulWithUnsigned32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathImulWithUnsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    314,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                314,
            ),
            UniquePtrJSCallReducerTestMathImulWithUnsigned32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathImulWithUnsigned32Test>>(TestFactoryImplVtable::<JSCallReducerTestMathImulWithUnsigned32Test>::new_js_call_reducer_test_math_imul_with_unsigned32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathImulWithUnsigned32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_IMUL_WITH_UNSIGNED32_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.imul
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathImulWithUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathImulWithUnsigned32Test),
    pub delete: unsafe fn(*mut JSCallReducerTestMathImulWithUnsigned32Test),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathImulWithUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathImulWithUnsigned32Test),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathImulWithUnsigned32Test),
    pub setup: unsafe fn(*mut JSCallReducerTestMathImulWithUnsigned32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_IMUL_WITH_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathImulWithUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathImulWithUnsigned32TestVtable {
        destroy: JSCallReducerTestMathImulWithUnsigned32Test::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathImulWithUnsigned32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathImulWithUnsigned32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Math.min

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMinWithNoArgumentsTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathMinWithNoArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"min".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_13(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 0),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        349,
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
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_number_constant(t_2.p(), {
                        <Matcher<f64>>::construct_from_value(t.p(), f64::INFINITY);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NO_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_min_with_no_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NO_ARGUMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathMinWithNoArgumentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathMinWithNoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                337,
            ),
            UniquePtrJSCallReducerTestMathMinWithNoArgumentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathMinWithNoArgumentsTest>>(TestFactoryImplVtable::<JSCallReducerTestMathMinWithNoArgumentsTest>::new_js_call_reducer_test_math_min_with_no_arguments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathMinWithNoArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NO_ARGUMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.min
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMinWithNoArgumentsTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathMinWithNoArgumentsTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathMinWithNoArgumentsTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathMinWithNoArgumentsTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathMinWithNoArgumentsTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathMinWithNoArgumentsTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathMinWithNoArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NO_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathMinWithNoArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathMinWithNoArgumentsTestVtable {
        destroy: JSCallReducerTestMathMinWithNoArgumentsTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathMinWithNoArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathMinWithNoArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMinWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathMinWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"min".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        366,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_speculative_to_number(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_min_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathMinWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathMinWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrJSCallReducerTestMathMinWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathMinWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestMathMinWithNumberTest>::new_js_call_reducer_test_math_min_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathMinWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMinWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathMinWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathMinWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathMinWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathMinWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathMinWithNumberTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathMinWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathMinWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathMinWithNumberTestVtable {
        destroy: JSCallReducerTestMathMinWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathMinWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathMinWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMinWithTwoArgumentsTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathMinWithTwoArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"min".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let p1 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_11(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 2),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        384,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                    is_number_min(
                        t_5.p(),
                        {
                            is_speculative_to_number(t_2.p(), {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            is_speculative_to_number(t_4.p(), {
                                <Matcher<*mut Node>>::construct_from_value(t_3.p(), p1);
                                t_3.live()
                            });
                            t_4.live()
                        },
                    );
                    t_5.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_TWO_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_min_with_two_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MIN_WITH_TWO_ARGUMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathMinWithTwoArgumentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathMinWithTwoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    370,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                370,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                370,
            ),
            UniquePtrJSCallReducerTestMathMinWithTwoArgumentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathMinWithTwoArgumentsTest>>(TestFactoryImplVtable::<JSCallReducerTestMathMinWithTwoArgumentsTest>::new_js_call_reducer_test_math_min_with_two_arguments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathMinWithTwoArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_MIN_WITH_TWO_ARGUMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMinWithTwoArgumentsTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathMinWithTwoArgumentsTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathMinWithTwoArgumentsTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathMinWithTwoArgumentsTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathMinWithTwoArgumentsTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathMinWithTwoArgumentsTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathMinWithTwoArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_TWO_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathMinWithTwoArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathMinWithTwoArgumentsTestVtable {
        destroy: JSCallReducerTestMathMinWithTwoArgumentsTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathMinWithTwoArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathMinWithTwoArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Math.max

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMaxWithNoArgumentsTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathMaxWithNoArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"max".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_13(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 0),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        405,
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
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_number_constant(t_2.p(), {
                        <Matcher<f64>>::construct_from_value(t.p(), -f64::INFINITY);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NO_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_max_with_no_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NO_ARGUMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathMaxWithNoArgumentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathMaxWithNoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    392,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                392,
            ),
            UniquePtrJSCallReducerTestMathMaxWithNoArgumentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathMaxWithNoArgumentsTest>>(TestFactoryImplVtable::<JSCallReducerTestMathMaxWithNoArgumentsTest>::new_js_call_reducer_test_math_max_with_no_arguments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathMaxWithNoArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NO_ARGUMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Math.max
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMaxWithNoArgumentsTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathMaxWithNoArgumentsTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathMaxWithNoArgumentsTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathMaxWithNoArgumentsTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathMaxWithNoArgumentsTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathMaxWithNoArgumentsTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathMaxWithNoArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NO_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathMaxWithNoArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathMaxWithNoArgumentsTestVtable {
        destroy: JSCallReducerTestMathMaxWithNoArgumentsTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathMaxWithNoArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathMaxWithNoArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMaxWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathMaxWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"max".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        422,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_speculative_to_number(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_max_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathMaxWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathMaxWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    409,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                409,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                409,
            ),
            UniquePtrJSCallReducerTestMathMaxWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathMaxWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestMathMaxWithNumberTest>::new_js_call_reducer_test_math_max_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathMaxWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMaxWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathMaxWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathMaxWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathMaxWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathMaxWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathMaxWithNumberTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathMaxWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathMaxWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathMaxWithNumberTestVtable {
        destroy: JSCallReducerTestMathMaxWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathMaxWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathMaxWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMaxWithTwoArgumentsTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestMathMaxWithTwoArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let jsfunction: *mut Node = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"max".as_ptr(), rt::zeroed!(allocator<i8>));
            JSCallReducerTest::math_function(this as *mut JSCallReducerTest, t.live())
        };
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let p1 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_11(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 2),
            jsfunction,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        441,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                    is_number_max(
                        t_5.p(),
                        {
                            is_speculative_to_number(t_2.p(), {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            is_speculative_to_number(t_4.p(), {
                                <Matcher<*mut Node>>::construct_from_value(t_3.p(), p1);
                                t_3.live()
                            });
                            t_4.live()
                        },
                    );
                    t_5.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_TWO_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_max_with_two_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MAX_WITH_TWO_ARGUMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestMathMaxWithTwoArgumentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MathMaxWithTwoArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                426,
            ),
            UniquePtrJSCallReducerTestMathMaxWithTwoArgumentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestMathMaxWithTwoArgumentsTest>>(TestFactoryImplVtable::<JSCallReducerTestMathMaxWithTwoArgumentsTest>::new_js_call_reducer_test_math_max_with_two_arguments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestMathMaxWithTwoArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_MATH_MAX_WITH_TWO_ARGUMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMaxWithTwoArgumentsTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestMathMaxWithTwoArgumentsTest),
    pub delete: unsafe fn(*mut JSCallReducerTestMathMaxWithTwoArgumentsTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestMathMaxWithTwoArgumentsTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestMathMaxWithTwoArgumentsTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestMathMaxWithTwoArgumentsTest),
    pub setup: unsafe fn(*mut JSCallReducerTestMathMaxWithTwoArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_TWO_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestMathMaxWithTwoArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestMathMaxWithTwoArgumentsTestVtable {
        destroy: JSCallReducerTestMathMaxWithTwoArgumentsTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestMathMaxWithTwoArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestMathMaxWithTwoArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// String.fromCharCode

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestStringFromSingleCharCodeWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestStringFromSingleCharCodeWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::string_function(this as *mut JSCallReducerTest, c"fromCharCode".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        463,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_string_from_single_char_code(t_3.p(), {
                        is_speculative_to_number(t_2.p(), {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_string_from_single_char_code_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestStringFromSingleCharCodeWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringFromSingleCharCodeWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                449,
            ),
            UniquePtrJSCallReducerTestStringFromSingleCharCodeWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestStringFromSingleCharCodeWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestStringFromSingleCharCodeWithNumberTest>::new_js_call_reducer_test_string_from_single_char_code_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestStringFromSingleCharCodeWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_NUMBER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // String.fromCharCode
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestStringFromSingleCharCodeWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithNumberTest),
    pub setup:
        unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestStringFromSingleCharCodeWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestStringFromSingleCharCodeWithNumberTestVtable {
        destroy: JSCallReducerTestStringFromSingleCharCodeWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestStringFromSingleCharCodeWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestStringFromSingleCharCodeWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::string_function(this as *mut JSCallReducerTest, c"fromCharCode".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::plain_primitive(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        482,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_string_from_single_char_code(t_3.p(), {
                        is_speculative_to_number(t_2.p(), {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        484,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_string_from_single_char_code_with_plain_primitive_test_test_info() {
    *JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringFromSingleCharCodeWithPlainPrimitive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    468,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                468,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                468,
            ),
            UniquePtrJSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest>>(TestFactoryImplVtable::<JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest>::new_js_call_reducer_test_string_from_single_char_code_with_plain_primitive_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_PLAIN_PRIMITIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest),
    pub delete: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest),
    pub setup: unsafe fn(
        *mut JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_PLAIN_PRIMITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTestVtable {
        destroy: JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Number.isFinite

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsFiniteTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestNumberIsFiniteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::number_function(this as *mut JSCallReducerTest, c"isFinite".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        504,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_object_is_finite_number(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        505,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_FINITE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_finite_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_FINITE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestNumberIsFiniteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberIsFinite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrJSCallReducerTestNumberIsFiniteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestNumberIsFiniteTest>>(TestFactoryImplVtable::<JSCallReducerTestNumberIsFiniteTest>::new_js_call_reducer_test_number_is_finite_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestNumberIsFiniteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_NUMBER_IS_FINITE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isFinite
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsFiniteTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestNumberIsFiniteTest),
    pub delete: unsafe fn(*mut JSCallReducerTestNumberIsFiniteTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestNumberIsFiniteTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestNumberIsFiniteTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestNumberIsFiniteTest),
    pub setup: unsafe fn(*mut JSCallReducerTestNumberIsFiniteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_FINITE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestNumberIsFiniteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestNumberIsFiniteTestVtable {
        destroy: JSCallReducerTestNumberIsFiniteTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestNumberIsFiniteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestNumberIsFiniteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Number.isInteger

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsIntegerWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestNumberIsIntegerWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::number_function(this as *mut JSCallReducerTest, c"isInteger".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        525,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_object_is_integer(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        526,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_INTEGER_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_integer_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_INTEGER_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestNumberIsIntegerWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberIsIntegerWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                511,
            ),
            UniquePtrJSCallReducerTestNumberIsIntegerWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestNumberIsIntegerWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestNumberIsIntegerWithNumberTest>::new_js_call_reducer_test_number_is_integer_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestNumberIsIntegerWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_NUMBER_IS_INTEGER_WITH_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isInteger
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsIntegerWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestNumberIsIntegerWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestNumberIsIntegerWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestNumberIsIntegerWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestNumberIsIntegerWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestNumberIsIntegerWithNumberTest),
    pub setup: unsafe fn(*mut JSCallReducerTestNumberIsIntegerWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_INTEGER_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestNumberIsIntegerWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestNumberIsIntegerWithNumberTestVtable {
        destroy: JSCallReducerTestNumberIsIntegerWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestNumberIsIntegerWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestNumberIsIntegerWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Number.isNaN

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsNaNWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestNumberIsNaNWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::number_function(this as *mut JSCallReducerTest, c"isNaN".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        546,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_object_is_nan(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        547,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_NAN_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_nan_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_NAN_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestNumberIsNaNWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberIsNaNWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    532,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                532,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                532,
            ),
            UniquePtrJSCallReducerTestNumberIsNaNWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestNumberIsNaNWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestNumberIsNaNWithNumberTest>::new_js_call_reducer_test_number_is_nan_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestNumberIsNaNWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_NUMBER_IS_NAN_WITH_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isNaN
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsNaNWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestNumberIsNaNWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestNumberIsNaNWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestNumberIsNaNWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestNumberIsNaNWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestNumberIsNaNWithNumberTest),
    pub setup: unsafe fn(*mut JSCallReducerTestNumberIsNaNWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_NAN_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestNumberIsNaNWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestNumberIsNaNWithNumberTestVtable {
        destroy: JSCallReducerTestNumberIsNaNWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestNumberIsNaNWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestNumberIsNaNWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Number.isSafeInteger

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::number_function(this as *mut JSCallReducerTest, c"isSafeInteger".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        567,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_object_is_safe_integer(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        568,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_SAFE_INTEGER_WITH_INTEGRAL32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_safe_integer_with_integral32_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_SAFE_INTEGER_WITH_INTEGRAL32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestNumberIsSafeIntegerWithIntegral32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberIsSafeIntegerWithIntegral32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    553,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                553,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                553,
            ),
            UniquePtrJSCallReducerTestNumberIsSafeIntegerWithIntegral32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test>>(TestFactoryImplVtable::<JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test>::new_js_call_reducer_test_number_is_safe_integer_with_integral32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_NUMBER_IS_SAFE_INTEGER_WITH_INTEGRAL32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.isSafeInteger
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsSafeIntegerWithIntegral32TestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test),
    pub delete: unsafe fn(*mut JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test),
    pub set_up: unsafe fn(*mut JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test),
    pub tear_down: unsafe fn(*mut JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test),
    pub test_body: unsafe fn(*mut JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test),
    pub setup:
        unsafe fn(*mut JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_SAFE_INTEGER_WITH_INTEGRAL32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestNumberIsSafeIntegerWithIntegral32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestNumberIsSafeIntegerWithIntegral32TestVtable {
        destroy: JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// isFinite

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestGlobalIsFiniteWithNumberTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestGlobalIsFiniteWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::global_function(this as *mut JSCallReducerTest, c"isFinite".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        588,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_number_is_finite(t_3.p(), {
                        is_speculative_to_number(t_2.p(), {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        589,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_GLOBAL_IS_FINITE_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_global_is_finite_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_GLOBAL_IS_FINITE_WITH_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestGlobalIsFiniteWithNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalIsFiniteWithNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    574,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                574,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                574,
            ),
            UniquePtrJSCallReducerTestGlobalIsFiniteWithNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestGlobalIsFiniteWithNumberTest>>(TestFactoryImplVtable::<JSCallReducerTestGlobalIsFiniteWithNumberTest>::new_js_call_reducer_test_global_is_finite_with_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestGlobalIsFiniteWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_GLOBAL_IS_FINITE_WITH_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // isFinite
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestGlobalIsFiniteWithNumberTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestGlobalIsFiniteWithNumberTest),
    pub delete: unsafe fn(*mut JSCallReducerTestGlobalIsFiniteWithNumberTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestGlobalIsFiniteWithNumberTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestGlobalIsFiniteWithNumberTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestGlobalIsFiniteWithNumberTest),
    pub setup: unsafe fn(*mut JSCallReducerTestGlobalIsFiniteWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_GLOBAL_IS_FINITE_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestGlobalIsFiniteWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestGlobalIsFiniteWithNumberTestVtable {
        destroy: JSCallReducerTestGlobalIsFiniteWithNumberTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestGlobalIsFiniteWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestGlobalIsFiniteWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// isNaN

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestGlobalIsNaNTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestGlobalIsNaNTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::global_function(this as *mut JSCallReducerTest, c"isNaN".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_12(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 1),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        609,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_number_is_nan(t_3.p(), {
                        is_speculative_to_number(t_2.p(), {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_GLOBAL_IS_NAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_global_is_nan_test_test_info() {
    *JS_CALL_REDUCER_TEST_GLOBAL_IS_NAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestGlobalIsNaNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalIsNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    595,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                595,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                595,
            ),
            UniquePtrJSCallReducerTestGlobalIsNaNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestGlobalIsNaNTest>>(TestFactoryImplVtable::<JSCallReducerTestGlobalIsNaNTest>::new_js_call_reducer_test_global_is_nan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestGlobalIsNaNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_GLOBAL_IS_NAN_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // isNaN
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestGlobalIsNaNTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestGlobalIsNaNTest),
    pub delete: unsafe fn(*mut JSCallReducerTestGlobalIsNaNTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestGlobalIsNaNTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestGlobalIsNaNTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestGlobalIsNaNTest),
    pub setup: unsafe fn(*mut JSCallReducerTestGlobalIsNaNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_GLOBAL_IS_NAN_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestGlobalIsNaNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestGlobalIsNaNTestVtable {
        destroy: JSCallReducerTestGlobalIsNaNTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestGlobalIsNaNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestGlobalIsNaNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Number.parseInt

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberParseIntTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestNumberParseIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = JSCallReducerTest::number_function(this as *mut JSCallReducerTest, c"parseInt".as_ptr());
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let p0 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let p1 = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let call = TFGraph::new_node_node_node_node_11(
            GraphTest::graph(this as *mut GraphTest),
            JSCallReducerTest::call(this as *mut JSCallReducerTest, 2),
            function,
            GraphTest::undefined_constant(this as *mut GraphTest),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, call);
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        631,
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
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_js_parse_int(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), p1);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                        632,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_PARSE_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_parse_int_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_PARSE_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestNumberParseIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberParseInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    616,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                616,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                616,
            ),
            UniquePtrJSCallReducerTestNumberParseIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestNumberParseIntTest>>(TestFactoryImplVtable::<JSCallReducerTestNumberParseIntTest>::new_js_call_reducer_test_number_parse_int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestNumberParseIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_NUMBER_PARSE_INT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Number.parseInt
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberParseIntTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestNumberParseIntTest),
    pub delete: unsafe fn(*mut JSCallReducerTestNumberParseIntTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestNumberParseIntTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestNumberParseIntTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestNumberParseIntTest),
    pub setup: unsafe fn(*mut JSCallReducerTestNumberParseIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_NUMBER_PARSE_INT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestNumberParseIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestNumberParseIntTestVtable {
        destroy: JSCallReducerTestNumberParseIntTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestNumberParseIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestNumberParseIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// JSConstructForwardAllArgs

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest {
    pub base: JSCallReducerTest,
}

impl JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let target = GraphTest::undefined_constant(this as *mut GraphTest);
        let new_target = GraphTest::undefined_constant(this as *mut GraphTest);
        let feedback = GraphTest::undefined_constant(this as *mut GraphTest);
        let context = GraphTest::undefined_constant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        // A frame state whose parameters input has been replaced by a DeadValue
        // node, nested inside an outer frame state so that the reducer takes the
        // inlined path.
        let dead_value = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead_value(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
                1,
            ),
            TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
            ),
        );
        let outer_frame_state = JSCallReducerTest::dummy_frame_state(this as *mut JSCallReducerTest);
        let function_info = CommonOperatorBuilder::create_frame_state_function_info(
            GraphTest::common(this as *mut GraphTest),
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let frame_state = TFGraph::new_node_node_node_node_14(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::frame_state(
                GraphTest::common(this as *mut GraphTest),
                BytecodeOffset::none(),
                OutputFrameStateCombine::ignore(),
                function_info,
            ),
            dead_value,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_frame_state,
        );
        let construct = TFGraph::new_node_node_node_node_13(
            GraphTest::graph(this as *mut GraphTest),
            JSOperatorBuilder::construct_forward_all_args(
                JSCallReducerTest::javascript(this as *mut JSCallReducerTest),
                &CallFrequency::new(),
                &FeedbackSource::new(),
            ),
            target,
            new_target,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = JSCallReducerTest::reduce(this as *mut JSCallReducerTest, construct);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        667,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_CONSTRUCT_FORWARD_ALL_ARGS_WITH_DEAD_PARAMETERS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_construct_forward_all_args_with_dead_parameters_test_test_info() {
    *JS_CALL_REDUCER_TEST_CONSTRUCT_FORWARD_ALL_ARGS_WITH_DEAD_PARAMETERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSCallReducerTestConstructForwardAllArgsWithDeadParametersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSCallReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstructForwardAllArgsWithDeadParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    638,
                );
                t_2.live()
            },
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                638,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".as_ptr(),
                638,
            ),
            UniquePtrJSCallReducerTestConstructForwardAllArgsWithDeadParametersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest>>(TestFactoryImplVtable::<JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest>::new_js_call_reducer_test_construct_forward_all_args_with_dead_parameters_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSCallReducerTest::construct(this as *mut JSCallReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_CALL_REDUCER_TEST_CONSTRUCT_FORWARD_ALL_ARGS_WITH_DEAD_PARAMETERS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // JSConstructForwardAllArgs
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerTest::destroy(this as *mut JSCallReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestConstructForwardAllArgsWithDeadParametersTestVtable {
    pub destroy: unsafe fn(*mut JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest),
    pub delete: unsafe fn(*mut JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest),
    pub set_up: unsafe fn(*mut JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest),
    pub tear_down: unsafe fn(*mut JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest),
    pub test_body: unsafe fn(*mut JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest),
    pub setup: unsafe fn(
        *mut JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CALL_REDUCER_TEST_CONSTRUCT_FORWARD_ALL_ARGS_WITH_DEAD_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSCallReducerTestConstructForwardAllArgsWithDeadParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerTestConstructForwardAllArgsWithDeadParametersTestVtable {
        destroy: JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest::destroy,
        delete: |p0| unsafe {
            JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
