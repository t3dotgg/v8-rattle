// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-visualizer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrGraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest,
    UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromEndTest,
    UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromStartTest,
    UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromEndTest,
    UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromStartTest,
    UniquePtrGraphVisualizerTestTestSourceIdAssignerTest, allocator, make_unique,
};
use crate::lib::ostream::shl_3;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_eq;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{GraphAsJSON, SourceIdAssigner, as_json_tf_graph};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_zone;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static DUMMY_OPERATOR1: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator1() {
    DUMMY_OPERATOR1.p().construct(
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"dummy".p(),
        1,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static DUMMY_OPERATOR6: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator6() {
    DUMMY_OPERATOR6.p().construct(
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"dummy".p(),
        6,
        0,
        0,
        1,
        0,
        0,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullInputReachableFromEndTest {
    pub base: TestWithZone,
}

rt::derives!(GraphVisualizerTestNodeWithNullInputReachableFromEndTest, base: TestWithZone);

impl GraphVisualizerTestNodeWithNullInputReachableFromEndTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = graph.new_node_2(common.start(0));
        graph.set_start(start);
        let k = graph.new_node_2(common.int32_constant(0));
        let phi = graph.new_node_with_2_nodes(common.phi(MachineRepresentation::Tagged, 1), k, start);
        phi.replace_input(0, Ptr::null());
        graph.set_end(phi);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        rt::object!(t = StdoutStream::construct());
        shl_3::<_, Ptr<GraphAsJSON>>(t, Ptr::to(&mut as_json_tf_graph(graph, table, table2)));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphVisualizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeWithNullInputReachableFromEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 32)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 32), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 32), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromEndTest>(TestFactoryImpl::<GraphVisualizerTestNodeWithNullInputReachableFromEndTest>::new_graph_visualizer_test_node_with_null_input_reachable_from_end_test())).0).release().cast())
    };
}

impl GraphVisualizerTestNodeWithNullInputReachableFromEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullInputReachableFromEndTestVtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromEndTest),
    pub delete: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromEndTest),
    pub set_up: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromEndTest),
    pub tear_down: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromEndTest),
    pub test_body: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromEndTest),
    pub setup:
        unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_END_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTestNodeWithNullInputReachableFromEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphVisualizerTestNodeWithNullInputReachableFromEndTestVtable {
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
pub struct GraphVisualizerTestNodeWithNullControlReachableFromEndTest {
    pub base: TestWithZone,
}

rt::derives!(GraphVisualizerTestNodeWithNullControlReachableFromEndTest, base: TestWithZone);

impl GraphVisualizerTestNodeWithNullControlReachableFromEndTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = graph.new_node_2(common.start(0));
        graph.set_start(start);
        let k = graph.new_node_2(common.int32_constant(0));
        let phi = graph.new_node_with_2_nodes(common.phi(MachineRepresentation::Tagged, 1), k, start);
        phi.replace_input(1, Ptr::null());
        graph.set_end(phi);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        rt::object!(t = StdoutStream::construct());
        shl_3::<_, Ptr<GraphAsJSON>>(t, Ptr::to(&mut as_json_tf_graph(graph, table, table2)));
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_with_null_control_reachable_from_end_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphVisualizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeWithNullControlReachableFromEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 49), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromEndTest>(TestFactoryImpl::<GraphVisualizerTestNodeWithNullControlReachableFromEndTest>::new_graph_visualizer_test_node_with_null_control_reachable_from_end_test())).0).release().cast())
    };
}

impl GraphVisualizerTestNodeWithNullControlReachableFromEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullControlReachableFromEndTestVtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromEndTest),
    pub delete: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromEndTest),
    pub set_up: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromEndTest),
    pub tear_down: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromEndTest),
    pub test_body: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromEndTest),
    pub setup: unsafe fn(
        *mut GraphVisualizerTestNodeWithNullControlReachableFromEndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_END_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTestNodeWithNullControlReachableFromEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphVisualizerTestNodeWithNullControlReachableFromEndTestVtable {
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
pub struct GraphVisualizerTestNodeWithNullInputReachableFromStartTest {
    pub base: TestWithZone,
}

rt::derives!(GraphVisualizerTestNodeWithNullInputReachableFromStartTest, base: TestWithZone);

impl GraphVisualizerTestNodeWithNullInputReachableFromStartTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = graph.new_node_2(common.start(0));
        graph.set_start(start);
        let k = graph.new_node_2(common.int32_constant(0));
        let phi = graph.new_node_with_2_nodes(common.phi(MachineRepresentation::Tagged, 1), k, start);
        phi.replace_input(0, Ptr::null());
        graph.set_end(start);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        rt::object!(t = StdoutStream::construct());
        shl_3::<_, Ptr<GraphAsJSON>>(t, Ptr::to(&mut as_json_tf_graph(graph, table, table2)));
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_with_null_input_reachable_from_start_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphVisualizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeWithNullInputReachableFromStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 66), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromStartTest>(TestFactoryImpl::<GraphVisualizerTestNodeWithNullInputReachableFromStartTest>::new_graph_visualizer_test_node_with_null_input_reachable_from_start_test())).0).release().cast())
    };
}

impl GraphVisualizerTestNodeWithNullInputReachableFromStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullInputReachableFromStartTestVtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromStartTest),
    pub delete: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromStartTest),
    pub set_up: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromStartTest),
    pub tear_down: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromStartTest),
    pub test_body: unsafe fn(*mut GraphVisualizerTestNodeWithNullInputReachableFromStartTest),
    pub setup: unsafe fn(
        *mut GraphVisualizerTestNodeWithNullInputReachableFromStartTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_START_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTestNodeWithNullInputReachableFromStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphVisualizerTestNodeWithNullInputReachableFromStartTestVtable {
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
pub struct GraphVisualizerTestNodeWithNullControlReachableFromStartTest {
    pub base: TestWithZone,
}

rt::derives!(GraphVisualizerTestNodeWithNullControlReachableFromStartTest, base: TestWithZone);

impl GraphVisualizerTestNodeWithNullControlReachableFromStartTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = graph.new_node_2(common.start(0));
        graph.set_start(start);
        let merge = graph.new_node_with_2_nodes(common.merge(2), start, start);
        merge.replace_input(1, Ptr::null());
        graph.set_end(merge);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        rt::object!(t = StdoutStream::construct());
        shl_3::<_, Ptr<GraphAsJSON>>(t, Ptr::to(&mut as_json_tf_graph(graph, table, table2)));
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_with_null_control_reachable_from_start_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphVisualizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeWithNullControlReachableFromStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 83)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 83), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 83), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromStartTest>(TestFactoryImpl::<GraphVisualizerTestNodeWithNullControlReachableFromStartTest>::new_graph_visualizer_test_node_with_null_control_reachable_from_start_test())).0).release().cast())
    };
}

impl GraphVisualizerTestNodeWithNullControlReachableFromStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullControlReachableFromStartTestVtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromStartTest),
    pub delete: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromStartTest),
    pub set_up: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromStartTest),
    pub tear_down: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromStartTest),
    pub test_body: unsafe fn(*mut GraphVisualizerTestNodeWithNullControlReachableFromStartTest),
    pub setup: unsafe fn(
        *mut GraphVisualizerTestNodeWithNullControlReachableFromStartTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_START_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTestNodeWithNullControlReachableFromStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphVisualizerTestNodeWithNullControlReachableFromStartTestVtable {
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
pub struct GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest {
    pub base: TestWithZone,
}

rt::derives!(GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest, base: TestWithZone);

impl GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = graph.new_node_2(common.start(0));
        graph.set_start(start);
        let n2 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), graph.start());
        let n3 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), graph.start());
        let n4 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n2);
        let n5 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n2);
        let n6 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n3);
        let n7 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n3);
        let n8 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n5);
        let n9 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n5);
        let n10 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n9);
        let n11 = graph.new_node_with_node(DUMMY_OPERATOR1.p(), n9);
        let mut end_dependencies: [Ptr<Node>; 6] = [n4, n8, n10, n11, n6, n7];
        let end = graph.new_node_with_input_count(DUMMY_OPERATOR6.p(), 6, end_dependencies.p().cast(), false);
        graph.set_end(end);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        rt::object!(t = StdoutStream::construct());
        shl_3::<_, Ptr<GraphAsJSON>>(t, Ptr::to(&mut as_json_tf_graph(graph, table, table2)));
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_NETWORK_OF_DUMMIES_REACHABLE_FROM_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_network_of_dummies_reachable_from_end_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_NETWORK_OF_DUMMIES_REACHABLE_FROM_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphVisualizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeNetworkOfDummiesReachableFromEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 98)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 98), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 98), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest>(TestFactoryImpl::<GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest>::new_graph_visualizer_test_node_network_of_dummies_reachable_from_end_test())).0).release().cast())
    };
}

impl GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_VISUALIZER_TEST_NODE_NETWORK_OF_DUMMIES_REACHABLE_FROM_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTestVtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest),
    pub delete: unsafe fn(*mut GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest),
    pub set_up: unsafe fn(*mut GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest),
    pub tear_down: unsafe fn(*mut GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest),
    pub test_body: unsafe fn(*mut GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest),
    pub setup: unsafe fn(
        *mut GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_VISUALIZER_TEST_NODE_NETWORK_OF_DUMMIES_REACHABLE_FROM_END_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTestVtable {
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
pub struct GraphVisualizerTestTestSourceIdAssignerTest {
    pub base: TestWithZone,
}

rt::derives!(GraphVisualizerTestTestSourceIdAssignerTest, base: TestWithZone);

impl GraphVisualizerTestTestSourceIdAssignerTest {
    pub unsafe fn test_body(&self) {
        let shared1 = Handle_2::<SharedFunctionInfo>::new();
        let shared2 = Handle_2::<SharedFunctionInfo>::new();
        rt::scoped!(SourceIdAssigner, assigner = SourceIdAssigner::new(2));
        let source_id1 = assigner.get_id_for(shared1);
        let source_id2 = assigner.get_id_for(shared2);
        check_eq!(source_id1, source_id2, c"source_id1 == source_id2");
        check_eq!(source_id1, assigner.get_id_at(0), c"source_id1 == assigner.GetIdAt(0)");
        check_eq!(source_id2, assigner.get_id_at(1), c"source_id2 == assigner.GetIdAt(1)");
    }
}

pub static GRAPH_VISUALIZER_TEST_TEST_SOURCE_ID_ASSIGNER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_test_source_id_assigner_test_test_info() {
    *GRAPH_VISUALIZER_TEST_TEST_SOURCE_ID_ASSIGNER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphVisualizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestSourceIdAssigner".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 123), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-visualizer-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphVisualizerTestTestSourceIdAssignerTest>(TestFactoryImpl::<GraphVisualizerTestTestSourceIdAssignerTest>::new_graph_visualizer_test_test_source_id_assigner_test())).0).release().cast())
    };
}

impl GraphVisualizerTestTestSourceIdAssignerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_VISUALIZER_TEST_TEST_SOURCE_ID_ASSIGNER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestTestSourceIdAssignerTestVtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTestTestSourceIdAssignerTest),
    pub delete: unsafe fn(*mut GraphVisualizerTestTestSourceIdAssignerTest),
    pub set_up: unsafe fn(*mut GraphVisualizerTestTestSourceIdAssignerTest),
    pub tear_down: unsafe fn(*mut GraphVisualizerTestTestSourceIdAssignerTest),
    pub test_body: unsafe fn(*mut GraphVisualizerTestTestSourceIdAssignerTest),
    pub setup: unsafe fn(*mut GraphVisualizerTestTestSourceIdAssignerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_VISUALIZER_TEST_TEST_SOURCE_ID_ASSIGNER_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTestTestSourceIdAssignerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphVisualizerTestTestSourceIdAssignerTestVtable {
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
