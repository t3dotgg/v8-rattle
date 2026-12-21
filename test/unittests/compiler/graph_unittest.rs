// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-unittest.cc, test/unittests/compiler/graph-unittest.h

use std::ptr;
use crate::lib::memory::{UniquePtrGraphTestNewNodeTest, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::OptionalPersistentHandlesScope;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball_predicates::is_any_hole_heap_object;
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::node_test_utils::is_heap_constant;
use crate::test_::unittests::copies::lib::memory::make_unique_graph_test_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_u32_u32, cmp_helper_ne_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_graph_test;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_ne,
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
pub struct GraphTest {
    pub base: TestWithNativeContextAndZone,
    pub data: unique_ptr<GraphTestData, default_delete<GraphTestData>>,
}

rt::derives!(GraphTest, base: TestWithNativeContextAndZone);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTestData {
    pub common: CommonOperatorBuilder,
    pub graph: TFGraph,
    pub broker: JSHeapBroker,
    pub broker_scope: JSHeapBrokerScopeForTesting,
    pub persistent_scope: OptionalPersistentHandlesScope,
    pub current_broker: CurrentHeapBrokerScope,
    pub source_positions: SourcePositionTable,
    pub node_origins: NodeOriginTable,
    pub tick_counter: TickCounter,
    pub num_parameters: i32,
}

impl GraphTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_TEST_VTABLE));
        self.data.destroy::<(), (), (), ()>();
        TestWithNativeContextAndZone::destroy(self);
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<Node> { self.graph().start() }

    #[inline]
    pub unsafe fn uint32_constant(&self, value: u32) -> Ptr<Node> { self.int32_constant(bit_cast::<i32, _>(value.p())) }

    #[inline]
    pub unsafe fn uint64_constant(&self, value: usize) -> Ptr<Node> {
        self.int64_constant(bit_cast::<isize, _>(value.p()))
    }

    #[inline]
    pub unsafe fn is_boolean_constant(&self, ret: Ptr<Matcher<Ptr<Node>>>, value: bool) {
        if value {
            self.is_true_constant(ret);
        } else {
            self.is_false_constant(ret);
        }
    }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.data.common.p() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.data.graph.p() }

    #[inline]
    pub unsafe fn source_positions(&self) -> Ptr<SourcePositionTable> { self.data.source_positions.p() }

    #[inline]
    pub unsafe fn node_origins(&self) -> Ptr<NodeOriginTable> { self.data.node_origins.p() }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.data.broker.p() }

    #[inline]
    pub unsafe fn canonical_handle<T: Copy>(&self, object: Tagged<T>) -> Handle_2<T> {
        self.broker().canonical_persistent_handle::<T, _, Handle_2<T>>(object)
    }

    #[inline]
    pub unsafe fn canonical_handle_handle<T: Copy>(&self, handle: Handle_2<T>) -> Handle_2<T> {
        self.canonical_handle(handle.deref())
    }

    #[inline]
    pub unsafe fn tick_counter(&self) -> Ptr<TickCounter> { self.data.tick_counter.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTestVtable {
    pub destroy: unsafe fn(*mut GraphTest),
    pub delete: unsafe fn(*mut GraphTest),
    pub set_up: unsafe fn(*mut GraphTest),
    pub tear_down: unsafe fn(*mut GraphTest),
    pub test_body: unsafe fn(*mut GraphTest),
    pub setup: unsafe fn(*mut GraphTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TEST_VTABLE: rt::Const<(rt::VTable<GraphTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphTestVtable {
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
pub struct TypedGraphTest {
    pub base: GraphTest,
    pub typer: Typer,
}

rt::derives!(TypedGraphTest, base: GraphTest);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedGraphTestVtable {
    pub destroy: unsafe fn(*mut TypedGraphTest),
    pub delete: unsafe fn(*mut TypedGraphTest),
    pub set_up: unsafe fn(*mut TypedGraphTest),
    pub tear_down: unsafe fn(*mut TypedGraphTest),
    pub test_body: unsafe fn(*mut TypedGraphTest),
    pub setup: unsafe fn(*mut TypedGraphTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_GRAPH_TEST_VTABLE: rt::Const<(rt::VTable<TypedGraphTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedGraphTestVtable {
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

impl GraphTest {
    pub unsafe fn construct(&self, num_parameters: i32) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_TEST_VTABLE));
        self.m().data = make_unique_graph_test_data(TestWithNativeContext::isolate(self), self.zone(), num_parameters);
    }

    pub unsafe fn reset(&self) {
        let num_parameters = self.data.num_parameters;
        self.data.assign_ptrrtcvoid(Ptr::null());
        self.zone().reset();
        self.data.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_graph_test_data(
                TestWithNativeContext::isolate(self),
                self.zone(),
                num_parameters,
            ))
            .0,
        ));
    }
}

impl GraphTestData {
    pub unsafe fn construct(&self, mut isolate: Ptr<Isolate>, zone: Ptr<Zone>, num_parameters: i32) {
        self.common.construct(zone);
        self.graph.construct(zone);
        self.broker.construct(isolate, zone);
        self.m().broker_scope = JSHeapBrokerScopeForTesting::with_isolate(self.broker.p(), isolate, zone);
        self.m().persistent_scope = OptionalPersistentHandlesScope::new();
        _ = CurrentHeapBrokerScope::new(self.broker.p());
        self.source_positions.construct(self.graph.p());
        self.node_origins.construct(self.graph.p());
        self.m().tick_counter = TickCounter::new();
        self.m().num_parameters = num_parameters;
        if !PersistentHandlesScope::is_active(isolate) {
            self.persistent_scope.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
        }
        self.graph.set_start(self.graph.new_node_2(self.common.start(num_parameters)));
        self.graph.set_end(self.graph.new_node_with_node(self.common.end(1), self.graph.start()));
        self.broker.set_target_native_context_ref(DirectHandle::from_handle(isolate.native_context()));
    }

    pub unsafe fn destroy(&self) {
        if self.persistent_scope.to_bool() {
            Ptr::to(&mut rt::scoped(self.persistent_scope.arrow_mut_2().detach()).0);
        }
        self.persistent_scope.destroy();
        self.broker_scope.destroy();
        self.broker.destroy();
    }
}

impl GraphTest {
    pub unsafe fn parameter(&self, index: i32) -> Ptr<Node> {
        self.graph().new_node_with_node(self.common().parameter(index, Ptr::null()), self.graph().start())
    }

    pub unsafe fn parameter_type(&self, type_: Type, index: i32) -> Ptr<Node> {
        let node = self.parameter(index);
        NodeProperties::set_type(node, type_);
        node
    }

    pub unsafe fn float32_constant(&self, value: f32) -> Ptr<Node> {
        self.graph().new_node_2(self.common().float32_constant(value))
    }

    pub unsafe fn float64_constant(&self, value: f64) -> Ptr<Node> {
        self.graph().new_node_2(self.common().float64_constant(value))
    }

    pub unsafe fn int32_constant(&self, value: i32) -> Ptr<Node> {
        self.graph().new_node_2(self.common().int32_constant(value))
    }

    pub unsafe fn int64_constant(&self, value: isize) -> Ptr<Node> {
        self.graph().new_node_2(self.common().int64_constant(value))
    }

    pub unsafe fn number_constant(&self, value: f64) -> Ptr<Node> {
        self.graph().new_node_2(self.common().number_constant(value))
    }

    pub unsafe fn heap_constant_no_hole(&self, value: Ptr<Handle_2<HeapObject>>) -> Ptr<Node> {
        check!(!is_any_hole_heap_object((*value).deref_heap_object()), c"!IsAnyHole(*value)");
        let node = self.graph().new_node_2(self.common().heap_constant(value));
        let type_ = Type::constant_js_heap_broker(self.broker(), Handle::from_handle(*value), self.zone());
        NodeProperties::set_type(node, type_);
        node
    }

    pub unsafe fn heap_constant_hole(&self, value: Ptr<Handle_2<HeapObject>>) -> Ptr<Node> {
        check!(is_any_hole_heap_object((*value).deref_heap_object()), c"IsAnyHole(*value)");
        let node = self.graph().new_node_2(self.common().heap_constant(value));
        let type_ = Type::constant_js_heap_broker(self.broker(), Handle::from_handle(*value), self.zone());
        NodeProperties::set_type(node, type_);
        node
    }

    pub unsafe fn false_constant(&self) -> Ptr<Node> {
        self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            TestWithNativeContext::factory(self).false_value(),
        )))
    }

    pub unsafe fn true_constant(&self) -> Ptr<Node> {
        self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            TestWithNativeContext::factory(self).true_value(),
        )))
    }

    pub unsafe fn undefined_constant(&self) -> Ptr<Node> {
        self.heap_constant_no_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            TestWithNativeContext::factory(self).undefined_value(),
        )))
    }

    pub unsafe fn empty_frame_state(&self) -> Ptr<Node> {
        let state_values = self.graph().new_node_2(self.common().state_values(0, SparseInputMask::dense()));
        let function_info = self.common().create_frame_state_function_info(
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle_2::new(),
            Handle_2::new(),
        );
        self.graph().new_node_with_6_nodes(
            self.common().frame_state(BytecodeOffset::none(), OutputFrameStateCombine::ignore(), function_info),
            state_values,
            state_values,
            state_values,
            self.number_constant(0.0),
            self.undefined_constant(),
            self.graph().start(),
        )
    }

    pub unsafe fn is_false_constant(&self, ret: Ptr<Matcher<Ptr<Node>>>) {
        is_heap_constant(ret, Handle_2::from_handle(TestWithNativeContext::factory(self).false_value()));
    }

    pub unsafe fn is_true_constant(&self, ret: Ptr<Matcher<Ptr<Node>>>) {
        is_heap_constant(ret, Handle_2::from_handle(TestWithNativeContext::factory(self).true_value()));
    }

    pub unsafe fn is_null_constant(&self, ret: Ptr<Matcher<Ptr<Node>>>) {
        is_heap_constant(ret, Handle_2::from_handle(TestWithNativeContext::factory(self).null_value()));
    }

    pub unsafe fn is_undefined_constant(&self, ret: Ptr<Matcher<Ptr<Node>>>) {
        is_heap_constant(ret, Handle_2::from_handle(TestWithNativeContext::factory(self).undefined_value()));
    }
}

impl TypedGraphTest {
    pub unsafe fn construct(&self, num_parameters: i32) {
        GraphTest::construct(self, num_parameters);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPED_GRAPH_TEST_VTABLE));
        self.typer.construct(
            self.broker(),
            <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
            self.graph(),
            self.tick_counter(),
        );
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPED_GRAPH_TEST_VTABLE));
        self.typer.destroy();
        GraphTest::destroy(self);
    }
}

pub static DUMMY_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_dummy_operator() {
    DUMMY_OPERATOR.start().construct(
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Dummy".p(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTestNewNodeTest {
    pub base: GraphTest,
}

rt::derives!(GraphTestNewNodeTest, base: GraphTest);

impl GraphTestNewNodeTest {
    pub unsafe fn test_body(&self) {
        let n0 = self.graph().new_node_2(DUMMY_OPERATOR.p());
        let n1 = self.graph().new_node_2(DUMMY_OPERATOR.p());
        expect_ne!(n0.p(), n1.p(), Node, c"n0", c"n1", c"../../test/unittests/compiler/graph-unittest.cc", 160);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_u32_u32(c"0u".p(), c"n0->id()".p(), Ptr::to(&mut 0), Ptr::to(&mut n0.id())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-unittest.cc".p(),
                        161,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_u32_u32(c"0u".p(), c"n1->id()".p(), Ptr::to(&mut 0), Ptr::to(&mut n1.id())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-unittest.cc".p(),
                        162,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32(c"n0->id()".p(), c"n1->id()".p(), Ptr::to(&mut n0.id()), Ptr::to(&mut n1.id())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-unittest.cc".p(),
                        163,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"&kDummyOperator".p(), c"n0->op()".p(), Ptr::to(&mut DUMMY_OPERATOR.p()), Ptr::to(&mut n0.op())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-unittest.cc".p(),
                        164,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"&kDummyOperator".p(), c"n1->op()".p(), Ptr::to(&mut DUMMY_OPERATOR.p()), Ptr::to(&mut n1.op())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-unittest.cc".p(),
                    165,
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
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NewNode".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    157,
                ))
                .0,
            ),
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-unittest.cc".p(),
                157,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-unittest.cc".p(),
                157,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphTestNewNodeTest>(
                    TestFactoryImpl::<GraphTestNewNodeTest>::new_graph_test_new_node_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphTestNewNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_TEST_NEW_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTestNewNodeTestVtable {
    pub destroy: unsafe fn(*mut GraphTestNewNodeTest),
    pub delete: unsafe fn(*mut GraphTestNewNodeTest),
    pub set_up: unsafe fn(*mut GraphTestNewNodeTest),
    pub tear_down: unsafe fn(*mut GraphTestNewNodeTest),
    pub test_body: unsafe fn(*mut GraphTestNewNodeTest),
    pub setup: unsafe fn(*mut GraphTestNewNodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TEST_NEW_NODE_TEST_VTABLE: rt::Const<(rt::VTable<GraphTestNewNodeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphTestNewNodeTestVtable {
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
