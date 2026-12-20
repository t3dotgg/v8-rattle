// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-unittest.cc, test/unittests/compiler/graph-unittest.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::memory::{
    UniquePtrGraphTestData, UniquePtrGraphTestNewNodeTest, UniquePtrPersistentHandles, allocator, make_unique,
};
use crate::lib::optional::{OptionalMoveBasePersistentHandlesScope, optional_2};
use crate::lib::string::basic_string;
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
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::is_any_hole_heap_object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::node_test_utils::is_heap_constant;
use crate::test_::unittests::copies::lib::memory::make_unique_0_graph_test_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_u32_u32, cmp_helper_ne_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_graph_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
    pub data: UniquePtrGraphTestData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTestData {
    pub common: CommonOperatorBuilder,
    pub graph: TFGraph,
    pub broker: JSHeapBroker,
    pub broker_scope: JSHeapBrokerScopeForTesting,
    pub persistent_scope: optional_2<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>,
    pub current_broker: CurrentHeapBrokerScope,
    pub source_positions: SourcePositionTable,
    pub node_origins: NodeOriginTable,
    pub tick_counter: TickCounter,
    pub num_parameters: i32,
}

impl GraphTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrGraphTestData::destroy_2::<()>(&raw mut (*this).data);
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> *mut Node { TFGraph::start(Self::graph(this)) }

    #[inline]
    pub unsafe fn uint32_constant(this: *mut Self, value: u32) -> *mut Node {
        Self::int32_constant(this, bit_cast::<u32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn uint64_constant(this: *mut Self, value: usize) -> *mut Node {
        Self::int64_constant(this, bit_cast::<usize, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn is_boolean_constant(ret: *mut Matcher<*mut Node>, this: *mut Self, value: bool) {
        if value {
            Self::is_true_constant(ret, this);
        } else {
            Self::is_false_constant(ret, this);
        }
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*(*this).data.arrow()).common }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*(*this).data.arrow()).graph }

    #[inline]
    pub unsafe fn source_positions(this: *mut Self) -> *mut SourcePositionTable {
        &raw mut (*(*this).data.arrow()).source_positions
    }

    #[inline]
    pub unsafe fn node_origins(this: *mut Self) -> *mut NodeOriginTable {
        &raw mut (*(*this).data.arrow()).node_origins
    }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*(*this).data.arrow()).broker }

    #[inline]
    pub unsafe fn canonical_handle<T: Copy>(this: *mut Self, object: Tagged<T>) -> Handle<T> {
        JSHeapBroker::canonical_persistent_handle::<T>(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn canonical_handle_handle<T: Copy>(this: *mut Self, handle: Handle<T>) -> Handle<T> {
        Self::canonical_handle::<T>(this, handle.deref())
    }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*(*this).data.arrow()).tick_counter }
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
    type_info: std::ptr::null(),
    slots: GraphTestVtable {
        destroy: GraphTest::destroy,
        delete: |p0| unsafe {
            GraphTest::destroy(p0);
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
pub struct TypedGraphTest {
    pub base: GraphTest,
    pub typer: Typer,
}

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
    type_info: std::ptr::null(),
    slots: TypedGraphTestVtable {
        destroy: TypedGraphTest::destroy,
        delete: |p0| unsafe {
            TypedGraphTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl GraphTest {
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) = &raw const GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).data = make_unique_0_graph_test_data(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            num_parameters,
        );
    }

    pub unsafe fn reset(this: *mut Self) {
        let num_parameters = (*(*this).data.arrow()).num_parameters;
        UniquePtrGraphTestData::assign_mutrtcvoid_mutrtcvoid(&raw mut (*this).data, std::ptr::null_mut::<rt::c_void>());
        Zone::reset(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        ));
        UniquePtrGraphTestData::assign_move_unique_ptr_move(
            &raw mut (*this).data,
            &mut rt::scoped(make_unique_0_graph_test_data(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
                num_parameters,
            ))
            .0,
        );
    }
}

impl GraphTestData {
    pub unsafe fn construct(this: *mut Self, mut isolate: *mut Isolate, zone: *mut Zone, num_parameters: i32) {
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
        TFGraph::construct(&raw mut (*this).graph, zone);
        JSHeapBroker::construct(&raw mut (*this).broker, isolate, zone);
        (*this).broker_scope = JSHeapBrokerScopeForTesting::with_isolate(&raw mut (*this).broker, isolate, zone);
        (*this).persistent_scope = optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::new();
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker);
        SourcePositionTable::construct(&raw mut (*this).source_positions, &raw mut (*this).graph);
        NodeOriginTable::construct(&raw mut (*this).node_origins, &raw mut (*this).graph);
        (*this).tick_counter = TickCounter::new();
        (*this).num_parameters = num_parameters;
        if !PersistentHandlesScope::is_active(isolate) {
            optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::emplace_3::<Isolate>(
                &raw mut (*this).persistent_scope,
                &raw mut isolate,
            );
        }
        TFGraph::set_start(
            &raw mut (*this).graph,
            TFGraph::new_node_2(
                &raw mut (*this).graph,
                CommonOperatorBuilder::start(&raw mut (*this).common, num_parameters),
            ),
        );
        TFGraph::set_end(
            &raw mut (*this).graph,
            TFGraph::new_node_operator_node(
                &raw mut (*this).graph,
                CommonOperatorBuilder::end(&raw mut (*this).common, 1),
                TFGraph::start(&raw const (*this).graph),
            ),
        );
        JSHeapBroker::set_target_native_context_ref(
            &raw mut (*this).broker,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        if optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::to_bool(
            &raw const (*this).persistent_scope,
        ) {
            &mut rt::scoped(PersistentHandlesScope::detach(optional_2::<
                PersistentHandlesScope,
                OptionalMoveBasePersistentHandlesScope,
            >::arrow_mut_2(
                &raw mut (*this).persistent_scope
            )))
            .0 as *mut UniquePtrPersistentHandles;
        }
        optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::destroy(
            &raw mut (*this).persistent_scope,
        );
        JSHeapBrokerScopeForTesting::destroy(&raw mut (*this).broker_scope);
        JSHeapBroker::destroy(&raw mut (*this).broker);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for GraphTestData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GraphTestData::destroy(this) }
}

impl GraphTest {
    pub unsafe fn parameter(this: *mut Self, index: i32) -> *mut Node {
        TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::parameter(Self::common(this), index, std::ptr::null::<i8>()),
            TFGraph::start(Self::graph(this)),
        )
    }

    pub unsafe fn parameter_type(this: *mut Self, type_: Type, index: i32) -> *mut Node {
        let node = Self::parameter(this, index);
        NodeProperties::set_type(node, type_);
        node
    }

    pub unsafe fn float32_constant(this: *mut Self, value: f32) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::float32_constant(Self::common(this), value))
    }

    pub unsafe fn float64_constant(this: *mut Self, value: f64) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::float64_constant(Self::common(this), value))
    }

    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::int32_constant(Self::common(this), value))
    }

    pub unsafe fn int64_constant(this: *mut Self, value: isize) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::int64_constant(Self::common(this), value))
    }

    pub unsafe fn number_constant(this: *mut Self, value: f64) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::number_constant(Self::common(this), value))
    }

    pub unsafe fn heap_constant_no_hole(this: *mut Self, value: *const Handle<HeapObject>) -> *mut Node {
        check!(!is_any_hole_heap_object((*value).deref_heap_object()), c"!IsAnyHole(*value)");
        let node =
            TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::heap_constant(Self::common(this), value));
        let type_ = Type::constant_js_heap_broker(
            Self::broker(this),
            Handle::<Object>::from_handle::<HeapObject>(*value),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        NodeProperties::set_type(node, type_);
        node
    }

    pub unsafe fn heap_constant_hole(this: *mut Self, value: *const Handle<HeapObject>) -> *mut Node {
        check!(is_any_hole_heap_object((*value).deref_heap_object()), c"IsAnyHole(*value)");
        let node =
            TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::heap_constant(Self::common(this), value));
        let type_ = Type::constant_js_heap_broker(
            Self::broker(this),
            Handle::<Object>::from_handle::<HeapObject>(*value),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        NodeProperties::set_type(node, type_);
        node
    }

    pub unsafe fn false_constant(this: *mut Self) -> *mut Node {
        Self::heap_constant_no_hole(
            this,
            &Handle::<HeapObject>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn true_constant(this: *mut Self) -> *mut Node {
        Self::heap_constant_no_hole(
            this,
            &Handle::<HeapObject>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn undefined_constant(this: *mut Self) -> *mut Node {
        Self::heap_constant_no_hole(
            this,
            &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn empty_frame_state(this: *mut Self) -> *mut Node {
        let state_values = TFGraph::new_node_2(
            Self::graph(this),
            CommonOperatorBuilder::state_values(Self::common(this), 0, SparseInputMask::dense()),
        );
        let function_info = CommonOperatorBuilder::create_frame_state_function_info(
            Self::common(this),
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        TFGraph::new_node_node_node_node_14(
            Self::graph(this),
            CommonOperatorBuilder::frame_state(
                Self::common(this),
                BytecodeOffset::none(),
                OutputFrameStateCombine::ignore(),
                function_info,
            ),
            state_values,
            state_values,
            state_values,
            Self::number_constant(this, 0.0),
            Self::undefined_constant(this),
            TFGraph::start(Self::graph(this)),
        )
    }

    pub unsafe fn is_false_constant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        is_heap_constant(
            ret,
            Handle::<HeapObject>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        );
    }

    pub unsafe fn is_true_constant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        is_heap_constant(
            ret,
            Handle::<HeapObject>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        );
    }

    pub unsafe fn is_null_constant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        is_heap_constant(
            ret,
            Handle::<HeapObject>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        );
    }

    pub unsafe fn is_undefined_constant(ret: *mut Matcher<*mut Node>, this: *mut Self) {
        is_heap_constant(
            ret,
            Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        );
    }
}

impl TypedGraphTest {
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        GraphTest::construct(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const TYPED_GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
        Typer::construct(
            &raw mut (*this).typer,
            GraphTest::broker(this as *mut GraphTest),
            <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TYPED_GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
        Typer::destroy(&raw mut (*this).typer);
        GraphTest::destroy(this as *mut GraphTest);
    }
}

pub static DUMMY_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_dummy_operator() {
    Operator::construct(
        DUMMY_OPERATOR.start(),
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Dummy".as_ptr(),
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

impl GraphTestNewNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), DUMMY_OPERATOR.p());
        let n1 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), DUMMY_OPERATOR.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<Node>(
                &raw mut gtest_ar,
                c"n0".as_ptr(),
                c"n1".as_ptr(),
                &raw const n0,
                &raw const n1,
            );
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"n0->id()".as_ptr(), &0, &Node::id(n0));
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"n1->id()".as_ptr(), &0, &Node::id(n1));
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u32(
                &raw mut gtest_ar,
                c"n0->id()".as_ptr(),
                c"n1->id()".as_ptr(),
                &Node::id(n0),
                &Node::id(n1),
            );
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"&kDummyOperator".as_ptr(),
                c"n0->op()".as_ptr(),
                &DUMMY_OPERATOR.p(),
                &Node::op(n0),
            );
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"&kDummyOperator".as_ptr(),
                c"n1->op()".as_ptr(),
                &DUMMY_OPERATOR.p(),
                &Node::op(n1),
            );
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
                        c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                        165,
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
        rt::temp!(t_4, UniquePtrGraphTestNewNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NewNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrGraphTestNewNodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphTestNewNodeTest>>(TestFactoryImplVtable::<
                    GraphTestNewNodeTest,
                >::new_graph_test_new_node_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphTestNewNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const GRAPH_TEST_NEW_NODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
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
        type_info: std::ptr::null(),
        slots: GraphTestNewNodeTestVtable {
            destroy: GraphTestNewNodeTest::destroy,
            delete: |p0| unsafe {
                GraphTestNewNodeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphTestNewNodeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
