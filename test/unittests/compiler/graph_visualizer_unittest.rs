// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-visualizer-unittest.cc

use crate::lib::memory::{
    UniquePtrGraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest,
    UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromEndTest,
    UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromStartTest,
    UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromEndTest,
    UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromStartTest,
    UniquePtrGraphVisualizerTestTestSourceIdAssignerTest, allocator, make_unique,
};
use crate::lib::ostream::shl_4;
use crate::lib::string::basic_string;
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
use crate::src::handles::handles::Handle;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_zone;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithZone, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static DUMMY_OPERATOR1: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator1() {
    Operator::construct(
        DUMMY_OPERATOR1.p(),
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"dummy".as_ptr(),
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
    Operator::construct(
        DUMMY_OPERATOR6.p(),
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"dummy".as_ptr(),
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl GraphVisualizerTestNodeWithNullInputReachableFromEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(graph, CommonOperatorBuilder::start(common, 0));
        TFGraph::set_start(graph, start);
        let k = TFGraph::new_node_2(graph, CommonOperatorBuilder::int32_constant(common, 0));
        let phi = TFGraph::new_node_node_operator_node(
            graph,
            CommonOperatorBuilder::phi(common, MachineRepresentation::Tagged, 1),
            k,
            start,
        );
        Node::replace_input(phi, 0, std::ptr::null_mut::<Node>());
        TFGraph::set_end(graph, phi);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl_4::<StdoutStream, *const GraphAsJSON>(t.live(), &as_json_tf_graph(graph, table, table2));
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeWithNullInputReachableFromEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphVisualizerTestNodeWithNullInputReachableFromEndTest>>(TestFactoryImplVtable::<GraphVisualizerTestNodeWithNullInputReachableFromEndTest>::new_graph_visualizer_test_node_with_null_input_reachable_from_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTestNodeWithNullInputReachableFromEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: GraphVisualizerTestNodeWithNullInputReachableFromEndTestVtable {
        destroy: GraphVisualizerTestNodeWithNullInputReachableFromEndTest::destroy,
        delete: |p0| unsafe {
            GraphVisualizerTestNodeWithNullInputReachableFromEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphVisualizerTestNodeWithNullInputReachableFromEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullControlReachableFromEndTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl GraphVisualizerTestNodeWithNullControlReachableFromEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(graph, CommonOperatorBuilder::start(common, 0));
        TFGraph::set_start(graph, start);
        let k = TFGraph::new_node_2(graph, CommonOperatorBuilder::int32_constant(common, 0));
        let phi = TFGraph::new_node_node_operator_node(
            graph,
            CommonOperatorBuilder::phi(common, MachineRepresentation::Tagged, 1),
            k,
            start,
        );
        Node::replace_input(phi, 1, std::ptr::null_mut::<Node>());
        TFGraph::set_end(graph, phi);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl_4::<StdoutStream, *const GraphAsJSON>(t.live(), &as_json_tf_graph(graph, table, table2));
        }
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_with_null_control_reachable_from_end_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeWithNullControlReachableFromEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromEndTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<GraphVisualizerTestNodeWithNullControlReachableFromEndTest>,
                >(TestFactoryImplVtable::<
                    GraphVisualizerTestNodeWithNullControlReachableFromEndTest,
                >::new_graph_visualizer_test_node_with_null_control_reachable_from_end_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTestNodeWithNullControlReachableFromEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: GraphVisualizerTestNodeWithNullControlReachableFromEndTestVtable {
        destroy: GraphVisualizerTestNodeWithNullControlReachableFromEndTest::destroy,
        delete: |p0| unsafe {
            GraphVisualizerTestNodeWithNullControlReachableFromEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphVisualizerTestNodeWithNullControlReachableFromEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullInputReachableFromStartTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl GraphVisualizerTestNodeWithNullInputReachableFromStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(graph, CommonOperatorBuilder::start(common, 0));
        TFGraph::set_start(graph, start);
        let k = TFGraph::new_node_2(graph, CommonOperatorBuilder::int32_constant(common, 0));
        let phi = TFGraph::new_node_node_operator_node(
            graph,
            CommonOperatorBuilder::phi(common, MachineRepresentation::Tagged, 1),
            k,
            start,
        );
        Node::replace_input(phi, 0, std::ptr::null_mut::<Node>());
        TFGraph::set_end(graph, start);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl_4::<StdoutStream, *const GraphAsJSON>(t.live(), &as_json_tf_graph(graph, table, table2));
        }
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_with_null_input_reachable_from_start_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeWithNullInputReachableFromStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrGraphVisualizerTestNodeWithNullInputReachableFromStartTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<GraphVisualizerTestNodeWithNullInputReachableFromStartTest>,
                >(TestFactoryImplVtable::<
                    GraphVisualizerTestNodeWithNullInputReachableFromStartTest,
                >::new_graph_visualizer_test_node_with_null_input_reachable_from_start_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTestNodeWithNullInputReachableFromStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_INPUT_REACHABLE_FROM_START_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: GraphVisualizerTestNodeWithNullInputReachableFromStartTestVtable {
        destroy: GraphVisualizerTestNodeWithNullInputReachableFromStartTest::destroy,
        delete: |p0| unsafe {
            GraphVisualizerTestNodeWithNullInputReachableFromStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphVisualizerTestNodeWithNullInputReachableFromStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeWithNullControlReachableFromStartTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl GraphVisualizerTestNodeWithNullControlReachableFromStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(graph, CommonOperatorBuilder::start(common, 0));
        TFGraph::set_start(graph, start);
        let merge = TFGraph::new_node_node_operator_node(graph, CommonOperatorBuilder::merge(common, 2), start, start);
        Node::replace_input(merge, 1, std::ptr::null_mut::<Node>());
        TFGraph::set_end(graph, merge);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl_4::<StdoutStream, *const GraphAsJSON>(t.live(), &as_json_tf_graph(graph, table, table2));
        }
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_with_null_control_reachable_from_start_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeWithNullControlReachableFromStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrGraphVisualizerTestNodeWithNullControlReachableFromStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphVisualizerTestNodeWithNullControlReachableFromStartTest>>(TestFactoryImplVtable::<GraphVisualizerTestNodeWithNullControlReachableFromStartTest>::new_graph_visualizer_test_node_with_null_control_reachable_from_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTestNodeWithNullControlReachableFromStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_VISUALIZER_TEST_NODE_WITH_NULL_CONTROL_REACHABLE_FROM_START_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: GraphVisualizerTestNodeWithNullControlReachableFromStartTestVtable {
        destroy: GraphVisualizerTestNodeWithNullControlReachableFromStartTest::destroy,
        delete: |p0| unsafe {
            GraphVisualizerTestNodeWithNullControlReachableFromStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphVisualizerTestNodeWithNullControlReachableFromStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(graph, CommonOperatorBuilder::start(common, 0));
        TFGraph::set_start(graph, start);
        let n2 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), TFGraph::start(graph));
        let n3 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), TFGraph::start(graph));
        let n4 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n2);
        let n5 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n2);
        let n6 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n3);
        let n7 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n3);
        let n8 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n5);
        let n9 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n5);
        let n10 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n9);
        let n11 = TFGraph::new_node_operator_node(graph, DUMMY_OPERATOR1.p(), n9);
        let mut end_dependencies: [*mut Node; 6] = [n4, n8, n10, n11, n6, n7];
        let end = TFGraph::new_node_with_input_count(
            graph,
            DUMMY_OPERATOR6.p(),
            6,
            &raw mut end_dependencies as *const *mut Node,
            false,
        );
        TFGraph::set_end(graph, end);
        rt::local!(table = SourcePositionTable::construct(graph));
        rt::local!(table2 = NodeOriginTable::construct(graph));
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl_4::<StdoutStream, *const GraphAsJSON>(t.live(), &as_json_tf_graph(graph, table, table2));
        }
    }
}

pub static GRAPH_VISUALIZER_TEST_NODE_NETWORK_OF_DUMMIES_REACHABLE_FROM_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_node_network_of_dummies_reachable_from_end_test_test_info() {
    *GRAPH_VISUALIZER_TEST_NODE_NETWORK_OF_DUMMIES_REACHABLE_FROM_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeNetworkOfDummiesReachableFromEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrGraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest>,
                >(TestFactoryImplVtable::<
                    GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest,
                >::new_graph_visualizer_test_node_network_of_dummies_reachable_from_end_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_VISUALIZER_TEST_NODE_NETWORK_OF_DUMMIES_REACHABLE_FROM_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTestVtable {
        destroy: GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest::destroy,
        delete: |p0| unsafe {
            GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphVisualizerTestNodeNetworkOfDummiesReachableFromEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTestTestSourceIdAssignerTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl GraphVisualizerTestTestSourceIdAssignerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let shared1 = Handle::<SharedFunctionInfo>::new();
        let shared2 = Handle::<SharedFunctionInfo>::new();
        rt::object!(assigner = SourceIdAssigner::construct(2));
        let source_id1 = SourceIdAssigner::get_id_for(assigner, shared1);
        let source_id2 = SourceIdAssigner::get_id_for(assigner, shared2);
        check_eq!(source_id1, source_id2, c"source_id1 == source_id2");
        check_eq!(source_id1, SourceIdAssigner::get_id_at(assigner, 0), c"source_id1 == assigner.GetIdAt(0)");
        check_eq!(source_id2, SourceIdAssigner::get_id_at(assigner, 1), c"source_id2 == assigner.GetIdAt(1)");
    }
}

pub static GRAPH_VISUALIZER_TEST_TEST_SOURCE_ID_ASSIGNER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_visualizer_test_test_source_id_assigner_test_test_info() {
    *GRAPH_VISUALIZER_TEST_TEST_SOURCE_ID_ASSIGNER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphVisualizerTestTestSourceIdAssignerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestSourceIdAssigner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrGraphVisualizerTestTestSourceIdAssignerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphVisualizerTestTestSourceIdAssignerTest>>(TestFactoryImplVtable::<GraphVisualizerTestTestSourceIdAssignerTest>::new_graph_visualizer_test_test_source_id_assigner_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTestTestSourceIdAssignerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_VISUALIZER_TEST_TEST_SOURCE_ID_ASSIGNER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: GraphVisualizerTestTestSourceIdAssignerTestVtable {
        destroy: GraphVisualizerTestTestSourceIdAssignerTest::destroy,
        delete: |p0| unsafe {
            GraphVisualizerTestTestSourceIdAssignerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphVisualizerTestTestSourceIdAssignerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
