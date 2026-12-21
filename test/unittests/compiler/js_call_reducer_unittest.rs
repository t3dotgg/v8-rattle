// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-call-reducer-unittest.cc

use std::ptr;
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
use crate::lib::string::{add_string_string, string};
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{AllocationType, ConvertReceiverMode, SpeculationMode};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::CallFeedbackRelation;
use crate::src::compiler::graph_reducer::{GraphReducer, Reduction};
use crate::src::compiler::js_call_reducer::{JSCallReducer, JSCallReducerFlag};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::{CallFrequency, JSCallOrConstructNode, JSOperatorBuilder};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::string::add;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::union::JSAny;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::test_::unittests::compiler::graph_unittest::TypedGraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_js_parse_int, is_number_clz32, is_number_constant, is_number_is_finite, is_number_is_nan, is_number_max,
    is_number_min, is_number_to_uint32, is_object_is_finite_number, is_object_is_integer, is_object_is_nan,
    is_object_is_safe_integer, is_speculative_to_number, is_string_from_single_char_code,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_js_call_reducer_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false_2, assert_true,
    assert_true_2,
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
pub struct JSCallReducerTest {
    pub base: TypedGraphTest,
    pub javascript: JSOperatorBuilder,
    pub deps: CompilationDependencies,
}

rt::derives!(JSCallReducerTest, base: TypedGraphTest);

impl JSCallReducerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedGraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_VTABLE));
        self.javascript.construct(self.zone());
        self.deps.construct(self.broker(), self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_VTABLE));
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
        rt::object!(
            reducer = JSCallReducer::construct(
                graph_reducer.cast(),
                jsgraph,
                self.broker(),
                self.zone(),
                <Flags<JSCallReducerFlag, u32>>::from_flag_js_call_reducer_flag(JSCallReducerFlag::NoFlags)
            )
        );
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.javascript.p() }

    #[inline]
    pub unsafe fn global_function(&self, name: Ptr<i8>) -> Ptr<Node> {
        let f = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Object::get_property_isolate(
                TestWithNativeContext::isolate(self),
                DirectHandle::from_handle_js_global_object(TestWithNativeContext::isolate(self).global_object()),
                DirectHandle::from_handle_string(
                    TestWithNativeContext::isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(name, AllocationType::Young),
                ),
            )
            .to_handle_checked_2(),
        );
        self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle_handle::<JSFunction>(f),
        )))
    }

    #[inline]
    pub unsafe fn math_function(&self, name: Ptr<string>) -> Ptr<Node> {
        let m = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(cast::<JSAny, Object, _, Handle<JSAny>>(
            JSReceiver::get_property(
                TestWithNativeContext::isolate(self),
                DirectHandle::from_handle_js_global_object(TestWithNativeContext::isolate(self).global_object()),
                DirectHandle::from_handle_string(
                    TestWithNativeContext::isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(c"Math".p(), AllocationType::Young),
                ),
            )
            .to_handle_checked_2(),
        ));
        let f = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Object::get_property_isolate(
                TestWithNativeContext::isolate(self),
                m,
                DirectHandle::from_handle_string(
                    TestWithNativeContext::isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(name.c_str(), AllocationType::Young),
                ),
            )
            .to_handle_checked_2(),
        );
        self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle_handle::<JSFunction>(f),
        )))
    }

    #[inline]
    pub unsafe fn string_function(&self, name: Ptr<i8>) -> Ptr<Node> {
        let m = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(cast::<JSAny, Object, _, Handle<JSAny>>(
            JSReceiver::get_property(
                TestWithNativeContext::isolate(self),
                DirectHandle::from_handle_js_global_object(TestWithNativeContext::isolate(self).global_object()),
                DirectHandle::from_handle_string(
                    TestWithNativeContext::isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(c"String".p(), AllocationType::Young),
                ),
            )
            .to_handle_checked_2(),
        ));
        let f = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Object::get_property_isolate(
                TestWithNativeContext::isolate(self),
                m,
                DirectHandle::from_handle_string(
                    TestWithNativeContext::isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(name, AllocationType::Young),
                ),
            )
            .to_handle_checked_2(),
        );
        self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle_handle::<JSFunction>(f),
        )))
    }

    #[inline]
    pub unsafe fn number_function(&self, name: Ptr<i8>) -> Ptr<Node> {
        let m = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(cast::<JSAny, Object, _, Handle<JSAny>>(
            JSReceiver::get_property(
                TestWithNativeContext::isolate(self),
                DirectHandle::from_handle_js_global_object(TestWithNativeContext::isolate(self).global_object()),
                DirectHandle::from_handle_string(
                    TestWithNativeContext::isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(c"Number".p(), AllocationType::Young),
                ),
            )
            .to_handle_checked_2(),
        ));
        let f = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Object::get_property_isolate(
                TestWithNativeContext::isolate(self),
                m,
                DirectHandle::from_handle_string(
                    TestWithNativeContext::isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(name, AllocationType::Young),
                ),
            )
            .to_handle_checked_2(),
        );
        self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle_handle::<JSFunction>(f),
        )))
    }

    #[inline]
    pub unsafe fn op_name_for(&self, ret: Ptr<string>, fnc: Ptr<i8>) {
        rt::scoped!(string, string_fnc = string::with_value(fnc, rt::zeroed!(allocator<i8>)));
        let initial = toupper(*fnc.add(0) as i32) as i8;
        rt::scoped!(string, t = string::with_value(c"Number".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = add(t.p(), initial));
        rt::object!(string, t_2 = string_fnc.substr(1, usize::MAX));
        add_string_string(ret, t_3, t_2);
    }

    #[inline]
    pub unsafe fn call(&self, arity: i32) -> Ptr<Operator> {
        rt::local!(spec_ = FeedbackVectorSpec::construct(self.zone()));
        spec_.add_call_ic_slot();
        let vector = FeedbackVector::new_for_testing(TestWithNativeContext::isolate(self), spec_);
        rt::local!(feedback = FeedbackSource::construct(vector, FeedbackSlot::with_id(0)));
        self.javascript().call(
            JSCallOrConstructNode::arity_for_argc(arity) as usize,
            Ptr::to(&mut CallFrequency::new()),
            feedback,
            ConvertReceiverMode::Any,
            SpeculationMode::AllowSpeculation,
            CallFeedbackRelation::Target,
        )
    }

    #[inline]
    pub unsafe fn dummy_frame_state(&self) -> Ptr<Node> {
        let function_info = self.common().create_frame_state_function_info(
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle_2::new(),
            Handle_2::new(),
        );
        self.graph().new_node_with_6_nodes(
            self.common().frame_state(BytecodeOffset::new(42), OutputFrameStateCombine::ignore(), function_info),
            self.graph().start(),
            self.graph().start(),
            self.graph().start(),
            self.graph().start(),
            self.graph().start(),
            self.graph().start(),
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
        type_info: ptr::null(),
        slots: JSCallReducerTestVtable {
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
pub struct JSCallReducerTestPromiseConstructorNoArgsTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestPromiseConstructorNoArgsTest, base: JSCallReducerTest);

impl JSCallReducerTestPromiseConstructorNoArgsTest {
    pub unsafe fn test_body(&self) {
        let promise = self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle::<JSFunction>(TestWithNativeContext::native_context(self).promise_function()),
        )));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let feedback = self.undefined_constant();
        let construct = self.graph().new_node_with_7_nodes(
            self.javascript().construct_u32(
                JSCallOrConstructNode::arity_for_argc(0) as u32,
                Ptr::to(&mut CallFrequency::new()),
                Ptr::to(&mut FeedbackSource::new()),
            ),
            promise,
            promise,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(construct);
        assert_false_2!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 144);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PromiseConstructorNoArgs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 129), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestPromiseConstructorNoArgsTest>(TestFactoryImpl::<JSCallReducerTestPromiseConstructorNoArgsTest>::new_js_call_reducer_test_promise_constructor_no_args_test())).0).release().cast())
    };
}

impl JSCallReducerTestPromiseConstructorNoArgsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_NO_ARGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestPromiseConstructorNoArgsTestVtable {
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
pub struct JSCallReducerTestPromiseConstructorSubclassTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestPromiseConstructorSubclassTest, base: JSCallReducerTest);

impl JSCallReducerTestPromiseConstructorSubclassTest {
    pub unsafe fn test_body(&self) {
        let promise = self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle::<JSFunction>(TestWithNativeContext::native_context(self).promise_function()),
        )));
        let new_target = self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle::<JSFunction>(TestWithNativeContext::native_context(self).array_function()),
        )));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let feedback = self.undefined_constant();
        let executor = self.undefined_constant();
        let construct = self.graph().new_node_with_8_nodes(
            self.javascript().construct_u32(
                JSCallOrConstructNode::arity_for_argc(1) as u32,
                Ptr::to(&mut CallFrequency::new()),
                Ptr::to(&mut FeedbackSource::new()),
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
        let r = self.reduce(construct);
        assert_false_2!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 165);
    }
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_SUBCLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_promise_constructor_subclass_test_test_info() {
    *JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_SUBCLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PromiseConstructorSubclass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 147), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestPromiseConstructorSubclassTest>(TestFactoryImpl::<JSCallReducerTestPromiseConstructorSubclassTest>::new_js_call_reducer_test_promise_constructor_subclass_test())).0).release().cast())
    };
}

impl JSCallReducerTestPromiseConstructorSubclassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_SUBCLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestPromiseConstructorSubclassTestVtable {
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
pub struct JSCallReducerTestPromiseConstructorBasicTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestPromiseConstructorBasicTest, base: JSCallReducerTest);

impl JSCallReducerTestPromiseConstructorBasicTest {
    pub unsafe fn test_body(&self) {
        let promise = self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle::<JSFunction>(TestWithNativeContext::native_context(self).promise_function()),
        )));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let feedback = self.undefined_constant();
        let executor = self.undefined_constant();
        let construct = self.graph().new_node_with_8_nodes(
            self.javascript().construct_u32(
                JSCallOrConstructNode::arity_for_argc(1) as u32,
                Ptr::to(&mut CallFrequency::new()),
                Ptr::to(&mut FeedbackSource::new()),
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
        let r = self.reduce(construct);
        assert_true_2!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 183);
    }
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_promise_constructor_basic_test_test_info() {
    *JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PromiseConstructorBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 168), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestPromiseConstructorBasicTest>(TestFactoryImpl::<JSCallReducerTestPromiseConstructorBasicTest>::new_js_call_reducer_test_promise_constructor_basic_test())).0).release().cast())
    };
}

impl JSCallReducerTestPromiseConstructorBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestPromiseConstructorBasicTestVtable {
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

/// Exactly the same as PromiseConstructorBasic which expects a reduction,
/// except that we invalidate the protector cell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestPromiseConstructorWithHookTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestPromiseConstructorWithHookTest, base: JSCallReducerTest);

impl JSCallReducerTestPromiseConstructorWithHookTest {
    pub unsafe fn test_body(&self) {
        let promise = self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            self.canonical_handle::<JSFunction>(TestWithNativeContext::native_context(self).promise_function()),
        )));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let feedback = self.undefined_constant();
        let executor = self.undefined_constant();
        let construct = self.graph().new_node_with_8_nodes(
            self.javascript().construct_u32(
                JSCallOrConstructNode::arity_for_argc(1) as u32,
                Ptr::to(&mut CallFrequency::new()),
                Ptr::to(&mut FeedbackSource::new()),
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
        Protectors::invalidate_promise_hook(TestWithNativeContext::isolate(self));
        let r = self.reduce(construct);
        assert_false_2!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 206);
    }
}

pub static JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_WITH_HOOK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_promise_constructor_with_hook_test_test_info() {
    *JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_WITH_HOOK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PromiseConstructorWithHook".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 188)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 188), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestPromiseConstructorWithHookTest>(TestFactoryImpl::<JSCallReducerTestPromiseConstructorWithHookTest>::new_js_call_reducer_test_promise_constructor_with_hook_test())).0).release().cast())
    };
}

impl JSCallReducerTestPromiseConstructorWithHookTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_PROMISE_CONSTRUCTOR_WITH_HOOK_TEST_VTABLE));
        // Exactly the same as PromiseConstructorBasic which expects a reduction,
        // except that we invalidate the protector cell.
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestPromiseConstructorWithHookTestVtable {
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
// Math unaries

pub static MATH_UNARIES: rt::Global<[Ptr<i8>; 26]> = rt::Global::new([
    Ptr::new(c"abs".as_ptr()),
    Ptr::new(c"acos".as_ptr()),
    Ptr::new(c"acosh".as_ptr()),
    Ptr::new(c"asin".as_ptr()),
    Ptr::new(c"asinh".as_ptr()),
    Ptr::new(c"atan".as_ptr()),
    Ptr::new(c"cbrt".as_ptr()),
    Ptr::new(c"ceil".as_ptr()),
    Ptr::new(c"cos".as_ptr()),
    Ptr::new(c"cosh".as_ptr()),
    Ptr::new(c"exp".as_ptr()),
    Ptr::new(c"expm1".as_ptr()),
    Ptr::new(c"floor".as_ptr()),
    Ptr::new(c"fround".as_ptr()),
    Ptr::new(c"log".as_ptr()),
    Ptr::new(c"log1p".as_ptr()),
    Ptr::new(c"log10".as_ptr()),
    Ptr::new(c"log2".as_ptr()),
    Ptr::new(c"round".as_ptr()),
    Ptr::new(c"sign".as_ptr()),
    Ptr::new(c"sin".as_ptr()),
    Ptr::new(c"sinh".as_ptr()),
    Ptr::new(c"sqrt".as_ptr()),
    Ptr::new(c"tan".as_ptr()),
    Ptr::new(c"tanh".as_ptr()),
    Ptr::new(c"trunc".as_ptr()),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathUnaryWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathUnaryWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestMathUnaryWithNumberTest {
    pub unsafe fn test_body(&self) {
        for fnc in rt::values_in(MATH_UNARIES.p()) {
            let mut fnc_done = false;
            while !fnc_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                        223,
                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"fnc\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_4(fnc),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !fnc_done {
                    {
                        let effect = self.graph().start();
                        let control = self.graph().start();
                        let context = self.undefined_constant();
                        let frame_state = self.dummy_frame_state();
                        let jsfunction = self.math_function(Ptr::to(
                            &mut rt::scoped(string::with_value(fnc, rt::zeroed!(allocator<i8>))).0,
                        ));
                        let p0 = self.parameter_type(Type::any(), 0);
                        let feedback = self.undefined_constant();
                        let call = self.graph().new_node_with_8_nodes(
                            self.call(1),
                            jsfunction,
                            self.undefined_constant(),
                            p0,
                            feedback,
                            context,
                            frame_state,
                            effect,
                            control,
                        );
                        let r = self.reduce(call);
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc",
                            c"r.Changed()",
                            235
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(string, t = self.op_name_for(fnc));
                            rt::object!(
                                PredicateFormatterFromMatcher<string>,
                                t_2 = make_predicate_formatter_from_matcher_2::<string>(t)
                            );
                            rt::temp!(t_3, string);
                            t_2.call_string::<true>(
                                gtest_ar.p(),
                                c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".p(),
                                {
                                    *t_3.p().m() = string::with_value(
                                        IrOpcode::mnemonic(r.replacement().opcode()),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                                    237,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    fnc_done = true;
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_UNARY_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_unary_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_UNARY_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathUnaryWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 222), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathUnaryWithNumberTest>(TestFactoryImpl::<JSCallReducerTestMathUnaryWithNumberTest>::new_js_call_reducer_test_math_unary_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathUnaryWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_UNARY_WITH_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathUnaryWithNumberTestVtable {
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
// Math binaries

pub static MATH_BINARIES: rt::Global<[Ptr<i8>; 2]> =
    rt::Global::new([Ptr::new(c"atan2".as_ptr()), Ptr::new(c"pow".as_ptr())]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathBinaryWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathBinaryWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestMathBinaryWithNumberTest {
    pub unsafe fn test_body(&self) {
        for fnc in rt::values_in(MATH_BINARIES.p()) {
            let mut fnc_done = false;
            while !fnc_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                        251,
                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"fnc\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_4(fnc),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !fnc_done {
                    {
                        let jsfunction = self.math_function(Ptr::to(
                            &mut rt::scoped(string::with_value(fnc, rt::zeroed!(allocator<i8>))).0,
                        ));
                        let effect = self.graph().start();
                        let control = self.graph().start();
                        let context = self.undefined_constant();
                        let frame_state = self.dummy_frame_state();
                        let p0 = self.parameter_type(Type::any(), 0);
                        let p1 = self.parameter_type(Type::any(), 0);
                        let feedback = self.undefined_constant();
                        let call = self.graph().new_node_with_9_nodes(
                            self.call(2),
                            jsfunction,
                            self.undefined_constant(),
                            p0,
                            p1,
                            feedback,
                            context,
                            frame_state,
                            effect,
                            control,
                        );
                        let r = self.reduce(call);
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc",
                            c"r.Changed()",
                            266
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(string, t = self.op_name_for(fnc));
                            rt::object!(
                                PredicateFormatterFromMatcher<string>,
                                t_2 = make_predicate_formatter_from_matcher_2::<string>(t)
                            );
                            rt::temp!(t_3, string);
                            t_2.call_string::<true>(
                                gtest_ar.p(),
                                c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".p(),
                                {
                                    *t_3.p().m() = string::with_value(
                                        IrOpcode::mnemonic(r.replacement().opcode()),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                                    268,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    fnc_done = true;
                }
            }
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_BINARY_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_binary_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_BINARY_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathBinaryWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 250)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 250), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 250), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathBinaryWithNumberTest>(TestFactoryImpl::<JSCallReducerTestMathBinaryWithNumberTest>::new_js_call_reducer_test_math_binary_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathBinaryWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_BINARY_WITH_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathBinaryWithNumberTestVtable {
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
// Math.clz32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathClz32WithUnsigned32Test {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathClz32WithUnsigned32Test, base: JSCallReducerTest);

impl JSCallReducerTestMathClz32WithUnsigned32Test {
    pub unsafe fn test_body(&self) {
        let jsfunction = self
            .math_function(Ptr::to(&mut rt::scoped(string::with_value(c"clz32".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::unsigned32(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            jsfunction,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 289);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_to_uint32(t_2));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_number_clz32(t_3));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    291,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_clz32_with_unsigned32_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathClz32WithUnsigned32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 275)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 275), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathClz32WithUnsigned32Test>(TestFactoryImpl::<JSCallReducerTestMathClz32WithUnsigned32Test>::new_js_call_reducer_test_math_clz32_with_unsigned32_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathClz32WithUnsigned32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Math.clz32
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathClz32WithUnsigned32TestVtable {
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
pub struct JSCallReducerTestMathClz32WithUnsigned32NoArgTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathClz32WithUnsigned32NoArgTest, base: JSCallReducerTest);

impl JSCallReducerTestMathClz32WithUnsigned32NoArgTest {
    pub unsafe fn test_body(&self) {
        let jsfunction = self
            .math_function(Ptr::to(&mut rt::scoped(string::with_value(c"clz32".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_7_nodes(
            self.call(0),
            jsfunction,
            self.undefined_constant(),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 307);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(32.0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    308,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_NO_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_clz32_with_unsigned32_no_arg_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_NO_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathClz32WithUnsigned32NoArg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 294), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathClz32WithUnsigned32NoArgTest>(TestFactoryImpl::<JSCallReducerTestMathClz32WithUnsigned32NoArgTest>::new_js_call_reducer_test_math_clz32_with_unsigned32_no_arg_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathClz32WithUnsigned32NoArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_CLZ32_WITH_UNSIGNED32_NO_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathClz32WithUnsigned32NoArgTestVtable {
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
// Math.imul

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathImulWithUnsigned32Test {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathImulWithUnsigned32Test, base: JSCallReducerTest);

impl JSCallReducerTestMathImulWithUnsigned32Test {
    pub unsafe fn test_body(&self) {
        let jsfunction =
            self.math_function(Ptr::to(&mut rt::scoped(string::with_value(c"imul".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::unsigned32(), 0);
        let p1 = self.parameter_type(Type::unsigned32(), 1);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_9_nodes(
            self.call(2),
            jsfunction,
            self.undefined_constant(),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 329);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(string, t = self.op_name_for(c"imul".p()));
            rt::object!(
                PredicateFormatterFromMatcher<string>,
                t_2 = make_predicate_formatter_from_matcher_2::<string>(t)
            );
            rt::temp!(t_3, string);
            t_2.call_string::<true>(gtest_ar.p(), c"std::string(IrOpcode::Mnemonic(r.replacement()->opcode()))".p(), {
                *t_3.p().m() =
                    string::with_value(IrOpcode::mnemonic(r.replacement().opcode()), rt::zeroed!(allocator<i8>));
                t_3.live()
            });
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    331,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_IMUL_WITH_UNSIGNED32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_imul_with_unsigned32_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_IMUL_WITH_UNSIGNED32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathImulWithUnsigned32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 314)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 314), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 314), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathImulWithUnsigned32Test>(TestFactoryImpl::<JSCallReducerTestMathImulWithUnsigned32Test>::new_js_call_reducer_test_math_imul_with_unsigned32_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathImulWithUnsigned32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_IMUL_WITH_UNSIGNED32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Math.imul
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathImulWithUnsigned32TestVtable {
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
// Math.min

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMinWithNoArgumentsTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathMinWithNoArgumentsTest, base: JSCallReducerTest);

impl JSCallReducerTestMathMinWithNoArgumentsTest {
    pub unsafe fn test_body(&self) {
        let jsfunction =
            self.math_function(Ptr::to(&mut rt::scoped(string::with_value(c"min".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_7_nodes(
            self.call(0),
            jsfunction,
            self.undefined_constant(),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 349);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, Matcher<f64>);
            t.p().construct_from_value(f64::INFINITY);
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t.live()));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    350,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NO_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_min_with_no_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NO_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathMinWithNoArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 337), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathMinWithNoArgumentsTest>(TestFactoryImpl::<JSCallReducerTestMathMinWithNoArgumentsTest>::new_js_call_reducer_test_math_min_with_no_arguments_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathMinWithNoArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NO_ARGUMENTS_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Math.min
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathMinWithNoArgumentsTestVtable {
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
pub struct JSCallReducerTestMathMinWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathMinWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestMathMinWithNumberTest {
    pub unsafe fn test_body(&self) {
        let jsfunction =
            self.math_function(Ptr::to(&mut rt::scoped(string::with_value(c"min".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            jsfunction,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 366);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    367,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_min_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathMinWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 353)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 353), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 353), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathMinWithNumberTest>(TestFactoryImpl::<JSCallReducerTestMathMinWithNumberTest>::new_js_call_reducer_test_math_min_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathMinWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_MIN_WITH_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathMinWithNumberTestVtable {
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
pub struct JSCallReducerTestMathMinWithTwoArgumentsTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathMinWithTwoArgumentsTest, base: JSCallReducerTest);

impl JSCallReducerTestMathMinWithTwoArgumentsTest {
    pub unsafe fn test_body(&self) {
        let jsfunction =
            self.math_function(Ptr::to(&mut rt::scoped(string::with_value(c"min".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let p1 = self.parameter_type(Type::any(), 1);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_9_nodes(
            self.call(2),
            jsfunction,
            self.undefined_constant(),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 384);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(p1));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_speculative_to_number(t_3));
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_number_min(t_2, t_4));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    386,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MIN_WITH_TWO_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_min_with_two_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MIN_WITH_TWO_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathMinWithTwoArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 370)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 370), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 370), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathMinWithTwoArgumentsTest>(TestFactoryImpl::<JSCallReducerTestMathMinWithTwoArgumentsTest>::new_js_call_reducer_test_math_min_with_two_arguments_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathMinWithTwoArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_MIN_WITH_TWO_ARGUMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathMinWithTwoArgumentsTestVtable {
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
// Math.max

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestMathMaxWithNoArgumentsTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathMaxWithNoArgumentsTest, base: JSCallReducerTest);

impl JSCallReducerTestMathMaxWithNoArgumentsTest {
    pub unsafe fn test_body(&self) {
        let jsfunction =
            self.math_function(Ptr::to(&mut rt::scoped(string::with_value(c"max".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_7_nodes(
            self.call(0),
            jsfunction,
            self.undefined_constant(),
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 405);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(-f64::INFINITY));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    406,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NO_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_max_with_no_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NO_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathMaxWithNoArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 392)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 392), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 392), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathMaxWithNoArgumentsTest>(TestFactoryImpl::<JSCallReducerTestMathMaxWithNoArgumentsTest>::new_js_call_reducer_test_math_max_with_no_arguments_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathMaxWithNoArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NO_ARGUMENTS_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Math.max
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathMaxWithNoArgumentsTestVtable {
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
pub struct JSCallReducerTestMathMaxWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathMaxWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestMathMaxWithNumberTest {
    pub unsafe fn test_body(&self) {
        let jsfunction =
            self.math_function(Ptr::to(&mut rt::scoped(string::with_value(c"max".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            jsfunction,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 422);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    423,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_max_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathMaxWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 409)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 409), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 409), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathMaxWithNumberTest>(TestFactoryImpl::<JSCallReducerTestMathMaxWithNumberTest>::new_js_call_reducer_test_math_max_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathMaxWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_MAX_WITH_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathMaxWithNumberTestVtable {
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
pub struct JSCallReducerTestMathMaxWithTwoArgumentsTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestMathMaxWithTwoArgumentsTest, base: JSCallReducerTest);

impl JSCallReducerTestMathMaxWithTwoArgumentsTest {
    pub unsafe fn test_body(&self) {
        let jsfunction =
            self.math_function(Ptr::to(&mut rt::scoped(string::with_value(c"max".p(), rt::zeroed!(allocator<i8>))).0));
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let p1 = self.parameter_type(Type::any(), 1);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_9_nodes(
            self.call(2),
            jsfunction,
            self.undefined_constant(),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 441);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(p1));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_speculative_to_number(t_3));
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_number_max(t_2, t_4));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    443,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_MATH_MAX_WITH_TWO_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_math_max_with_two_arguments_test_test_info() {
    *JS_CALL_REDUCER_TEST_MATH_MAX_WITH_TWO_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MathMaxWithTwoArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 426)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 426), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestMathMaxWithTwoArgumentsTest>(TestFactoryImpl::<JSCallReducerTestMathMaxWithTwoArgumentsTest>::new_js_call_reducer_test_math_max_with_two_arguments_test())).0).release().cast())
    };
}

impl JSCallReducerTestMathMaxWithTwoArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_MATH_MAX_WITH_TWO_ARGUMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestMathMaxWithTwoArgumentsTestVtable {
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
// String.fromCharCode

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestStringFromSingleCharCodeWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestStringFromSingleCharCodeWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestStringFromSingleCharCodeWithNumberTest {
    pub unsafe fn test_body(&self) {
        let function = self.string_function(c"fromCharCode".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 463);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_string_from_single_char_code(t_2));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    465,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_string_from_single_char_code_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringFromSingleCharCodeWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 449)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 449), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 449), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestStringFromSingleCharCodeWithNumberTest>(TestFactoryImpl::<JSCallReducerTestStringFromSingleCharCodeWithNumberTest>::new_js_call_reducer_test_string_from_single_char_code_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestStringFromSingleCharCodeWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_NUMBER_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // String.fromCharCode
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestStringFromSingleCharCodeWithNumberTestVtable {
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
pub struct JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest, base: JSCallReducerTest);

impl JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest {
    pub unsafe fn test_body(&self) {
        let function = self.string_function(c"fromCharCode".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::plain_primitive(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 482);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_string_from_single_char_code(t_2));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    484,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_string_from_single_char_code_with_plain_primitive_test_test_info() {
    *JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringFromSingleCharCodeWithPlainPrimitive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 468)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 468), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 468), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest>(TestFactoryImpl::<JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest>::new_js_call_reducer_test_string_from_single_char_code_with_plain_primitive_test())).0).release().cast())
    };
}

impl JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_STRING_FROM_SINGLE_CHAR_CODE_WITH_PLAIN_PRIMITIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestStringFromSingleCharCodeWithPlainPrimitiveTestVtable {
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
// Number.isFinite

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsFiniteTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestNumberIsFiniteTest, base: JSCallReducerTest);

impl JSCallReducerTestNumberIsFiniteTest {
    pub unsafe fn test_body(&self) {
        let function = self.number_function(c"isFinite".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 504);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_object_is_finite_number(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    505,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_FINITE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_finite_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_FINITE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberIsFinite".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 490), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestNumberIsFiniteTest>(TestFactoryImpl::<JSCallReducerTestNumberIsFiniteTest>::new_js_call_reducer_test_number_is_finite_test())).0).release().cast())
    };
}

impl JSCallReducerTestNumberIsFiniteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_NUMBER_IS_FINITE_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Number.isFinite
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestNumberIsFiniteTestVtable {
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
// Number.isInteger

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsIntegerWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestNumberIsIntegerWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestNumberIsIntegerWithNumberTest {
    pub unsafe fn test_body(&self) {
        let function = self.number_function(c"isInteger".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 525);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_object_is_integer(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    526,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_INTEGER_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_integer_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_INTEGER_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberIsIntegerWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 511)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 511), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 511), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestNumberIsIntegerWithNumberTest>(TestFactoryImpl::<JSCallReducerTestNumberIsIntegerWithNumberTest>::new_js_call_reducer_test_number_is_integer_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestNumberIsIntegerWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_NUMBER_IS_INTEGER_WITH_NUMBER_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Number.isInteger
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestNumberIsIntegerWithNumberTestVtable {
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
// Number.isNaN

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsNaNWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestNumberIsNaNWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestNumberIsNaNWithNumberTest {
    pub unsafe fn test_body(&self) {
        let function = self.number_function(c"isNaN".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 546);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_object_is_nan(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    547,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_NAN_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_nan_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_NAN_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberIsNaNWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 532)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 532), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 532), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestNumberIsNaNWithNumberTest>(TestFactoryImpl::<JSCallReducerTestNumberIsNaNWithNumberTest>::new_js_call_reducer_test_number_is_nan_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestNumberIsNaNWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_NUMBER_IS_NAN_WITH_NUMBER_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Number.isNaN
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestNumberIsNaNWithNumberTestVtable {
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
// Number.isSafeInteger

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test, base: JSCallReducerTest);

impl JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test {
    pub unsafe fn test_body(&self) {
        let function = self.number_function(c"isSafeInteger".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 567);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_object_is_safe_integer(t));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    568,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_IS_SAFE_INTEGER_WITH_INTEGRAL32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_is_safe_integer_with_integral32_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_IS_SAFE_INTEGER_WITH_INTEGRAL32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberIsSafeIntegerWithIntegral32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 553)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 553), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 553), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestNumberIsSafeIntegerWithIntegral32Test>(TestFactoryImpl::<JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test>::new_js_call_reducer_test_number_is_safe_integer_with_integral32_test())).0).release().cast())
    };
}

impl JSCallReducerTestNumberIsSafeIntegerWithIntegral32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_NUMBER_IS_SAFE_INTEGER_WITH_INTEGRAL32_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Number.isSafeInteger
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestNumberIsSafeIntegerWithIntegral32TestVtable {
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
// isFinite

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestGlobalIsFiniteWithNumberTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestGlobalIsFiniteWithNumberTest, base: JSCallReducerTest);

impl JSCallReducerTestGlobalIsFiniteWithNumberTest {
    pub unsafe fn test_body(&self) {
        let function = self.global_function(c"isFinite".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 588);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_is_finite(t_2));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    589,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_GLOBAL_IS_FINITE_WITH_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_global_is_finite_with_number_test_test_info() {
    *JS_CALL_REDUCER_TEST_GLOBAL_IS_FINITE_WITH_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"GlobalIsFiniteWithNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 574)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 574), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 574), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestGlobalIsFiniteWithNumberTest>(TestFactoryImpl::<JSCallReducerTestGlobalIsFiniteWithNumberTest>::new_js_call_reducer_test_global_is_finite_with_number_test())).0).release().cast())
    };
}

impl JSCallReducerTestGlobalIsFiniteWithNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_GLOBAL_IS_FINITE_WITH_NUMBER_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // isFinite
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestGlobalIsFiniteWithNumberTestVtable {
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
// isNaN

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestGlobalIsNaNTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestGlobalIsNaNTest, base: JSCallReducerTest);

impl JSCallReducerTestGlobalIsNaNTest {
    pub unsafe fn test_body(&self) {
        let function = self.global_function(c"isNaN".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_8_nodes(
            self.call(1),
            function,
            self.undefined_constant(),
            p0,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 609);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_speculative_to_number(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_is_nan(t_2));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    610,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_GLOBAL_IS_NAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_global_is_nan_test_test_info() {
    *JS_CALL_REDUCER_TEST_GLOBAL_IS_NAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalIsNaN".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    595,
                ))
                .0,
            ),
            get_type_id_js_call_reducer_test(),
            SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                595,
            ),
            SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                595,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestGlobalIsNaNTest>(
                    TestFactoryImpl::<JSCallReducerTestGlobalIsNaNTest>::new_js_call_reducer_test_global_is_nan_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JSCallReducerTestGlobalIsNaNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_GLOBAL_IS_NAN_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // isNaN
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestGlobalIsNaNTestVtable {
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
// Number.parseInt

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestNumberParseIntTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestNumberParseIntTest, base: JSCallReducerTest);

impl JSCallReducerTestNumberParseIntTest {
    pub unsafe fn test_body(&self) {
        let function = self.number_function(c"parseInt".p());
        let effect = self.graph().start();
        let control = self.graph().start();
        let context = self.undefined_constant();
        let frame_state = self.dummy_frame_state();
        let p0 = self.parameter_type(Type::any(), 0);
        let p1 = self.parameter_type(Type::any(), 1);
        let feedback = self.undefined_constant();
        let call = self.graph().new_node_with_9_nodes(
            self.call(2),
            function,
            self.undefined_constant(),
            p0,
            p1,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(call);
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 631);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(p1));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_js_parse_int(t, t_2));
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
                    c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(),
                    632,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_CALL_REDUCER_TEST_NUMBER_PARSE_INT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_number_parse_int_test_test_info() {
    *JS_CALL_REDUCER_TEST_NUMBER_PARSE_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberParseInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 616)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 616), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 616), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestNumberParseIntTest>(TestFactoryImpl::<JSCallReducerTestNumberParseIntTest>::new_js_call_reducer_test_number_parse_int_test())).0).release().cast())
    };
}

impl JSCallReducerTestNumberParseIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_NUMBER_PARSE_INT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Number.parseInt
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestNumberParseIntTestVtable {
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
// JSConstructForwardAllArgs

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest {
    pub base: JSCallReducerTest,
}

rt::derives!(JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest, base: JSCallReducerTest);

impl JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest {
    pub unsafe fn test_body(&self) {
        let target = self.undefined_constant();
        let new_target = self.undefined_constant();
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        // A frame state whose parameters input has been replaced by a DeadValue
        // node, nested inside an outer frame state so that the reducer takes the
        // inlined path.
        let dead_value = self.graph().new_node_with_node(
            self.common().dead_value(MachineRepresentation::Tagged, 1),
            self.graph().new_node_2(self.common().dead()),
        );
        let outer_frame_state = self.dummy_frame_state();
        let function_info = self.common().create_frame_state_function_info(
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle_2::new(),
            Handle_2::new(),
        );
        let frame_state = self.graph().new_node_with_6_nodes(
            self.common().frame_state(BytecodeOffset::none(), OutputFrameStateCombine::ignore(), function_info),
            dead_value,
            self.graph().start(),
            self.graph().start(),
            self.graph().start(),
            self.graph().start(),
            outer_frame_state,
        );
        let construct = self.graph().new_node_with_7_nodes(
            self.javascript()
                .construct_forward_all_args(Ptr::to(&mut CallFrequency::new()), Ptr::to(&mut FeedbackSource::new())),
            target,
            new_target,
            feedback,
            context,
            frame_state,
            effect,
            control,
        );
        let r = self.reduce(construct);
        assert_false_2!(r.changed(), c"../../test/unittests/compiler/js-call-reducer-unittest.cc", c"r.Changed()", 667);
    }
}

pub static JS_CALL_REDUCER_TEST_CONSTRUCT_FORWARD_ALL_ARGS_WITH_DEAD_PARAMETERS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_call_reducer_test_construct_forward_all_args_with_dead_parameters_test_test_info() {
    *JS_CALL_REDUCER_TEST_CONSTRUCT_FORWARD_ALL_ARGS_WITH_DEAD_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSCallReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructForwardAllArgsWithDeadParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 638)).0), get_type_id_js_call_reducer_test(), SuiteApiResolver::<JSCallReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 638), SuiteApiResolver::<JSCallReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-call-reducer-unittest.cc".p(), 638), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSCallReducerTestConstructForwardAllArgsWithDeadParametersTest>(TestFactoryImpl::<JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest>::new_js_call_reducer_test_construct_forward_all_args_with_dead_parameters_test())).0).release().cast())
    };
}

impl JSCallReducerTestConstructForwardAllArgsWithDeadParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSCallReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CALL_REDUCER_TEST_CONSTRUCT_FORWARD_ALL_ARGS_WITH_DEAD_PARAMETERS_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSConstructForwardAllArgs
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSCallReducerTestConstructForwardAllArgsWithDeadParametersTestVtable {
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
