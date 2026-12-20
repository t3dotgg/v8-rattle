// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-visualizer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_e71b_de71b, make_unique_T_712, unique_ptr_361e, unique_ptr_394f, unique_ptr_9f6f, unique_ptr_b038,
    unique_ptr_b075,
};
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{AsJSON_TFGraph_ref, SourceIdAssigner};
use crate::src::handles::handles::Handle;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::copies::lib::__ostream::basic_ostream::op_shl_StdoutStream_GraphAsJSON_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithZone;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static dummy_operator1: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator1() {
    Operator::ctor(
        dummy_operator1.p(),
        IrOpcode::kParameter as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoWrite),
        c"dummy".as_ptr(),
        1,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static dummy_operator6: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator6() {
    Operator::ctor(
        dummy_operator6.p(),
        IrOpcode::kParameter as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoWrite),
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
pub struct GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_vtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test),
    pub delete: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test),
    pub SetUp: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test),
    pub TearDown: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test),
    pub TestBody: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test),
    pub Setup: unsafe fn(
        *mut GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_vtable {
        destroy: GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test::dtor,
        delete: |p0| unsafe {
            GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let start = TFGraph::NewNode(graph, CommonOperatorBuilder::Start(common, 0));
        TFGraph::SetStart(graph, start);
        let k = TFGraph::NewNode(graph, CommonOperatorBuilder::Int32Constant(common, 0));
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr(
            graph,
            CommonOperatorBuilder::Phi(common, machine_representation::kTagged, 1),
            k,
            start,
        );
        Node::ReplaceInput(phi, 0, std::ptr::null_mut::<Node>());
        TFGraph::SetEnd(graph, phi);
        rt::local!(table, SourcePositionTable);
        SourcePositionTable::ctor(table, graph);
        rt::local!(table2, NodeOriginTable);
        NodeOriginTable::ctor_TFGraph_ptr(table2, graph);
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            op_shl_StdoutStream_GraphAsJSON_0(t_1.live(), &AsJSON_TFGraph_ref(graph, table, table2));
        }
    }
}

pub static GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_test_info_() {
    *GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeWithNullInputReachableFromEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                32,
            ),
            unique_ptr_9f6f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test>,
                >(TestFactoryImpl::<
                    GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test,
                >::internal_new_89400());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTest_NodeWithNullInputReachableFromEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_vtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test),
    pub delete: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test),
    pub SetUp: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test),
    pub TearDown: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test),
    pub TestBody: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test),
    pub Setup: unsafe fn(
        *mut GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_vtable {
        destroy: GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test::dtor,
        delete: |p0| unsafe {
            GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let start = TFGraph::NewNode(graph, CommonOperatorBuilder::Start(common, 0));
        TFGraph::SetStart(graph, start);
        let k = TFGraph::NewNode(graph, CommonOperatorBuilder::Int32Constant(common, 0));
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr(
            graph,
            CommonOperatorBuilder::Phi(common, machine_representation::kTagged, 1),
            k,
            start,
        );
        Node::ReplaceInput(phi, 1, std::ptr::null_mut::<Node>());
        TFGraph::SetEnd(graph, phi);
        rt::local!(table, SourcePositionTable);
        SourcePositionTable::ctor(table, graph);
        rt::local!(table2, NodeOriginTable);
        NodeOriginTable::ctor_TFGraph_ptr(table2, graph);
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            op_shl_StdoutStream_GraphAsJSON_0(t_1.live(), &AsJSON_TFGraph_ref(graph, table, table2));
        }
    }
}

pub static GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_test_info_() {
    *GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e71b_de71b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeWithNullControlReachableFromEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                49,
            ),
            __Cr_unique_ptr_e71b_de71b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test>,
                >(TestFactoryImpl::<
                    GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test,
                >::internal_new_65f6b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTest_NodeWithNullControlReachableFromEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_vtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test),
    pub delete: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test),
    pub SetUp: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test),
    pub TearDown: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test),
    pub TestBody: unsafe fn(*mut GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test),
    pub Setup: unsafe fn(
        *mut GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_vtable {
        destroy: GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test::dtor,
        delete: |p0| unsafe {
            GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let start = TFGraph::NewNode(graph, CommonOperatorBuilder::Start(common, 0));
        TFGraph::SetStart(graph, start);
        let k = TFGraph::NewNode(graph, CommonOperatorBuilder::Int32Constant(common, 0));
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr(
            graph,
            CommonOperatorBuilder::Phi(common, machine_representation::kTagged, 1),
            k,
            start,
        );
        Node::ReplaceInput(phi, 0, std::ptr::null_mut::<Node>());
        TFGraph::SetEnd(graph, start);
        rt::local!(table, SourcePositionTable);
        SourcePositionTable::ctor(table, graph);
        rt::local!(table2, NodeOriginTable);
        NodeOriginTable::ctor_TFGraph_ptr(table2, graph);
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            op_shl_StdoutStream_GraphAsJSON_0(t_1.live(), &AsJSON_TFGraph_ref(graph, table, table2));
        }
    }
}

pub static GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_test_info_() {
    *GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b038);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeWithNullInputReachableFromStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_b038::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test>,
                >(TestFactoryImpl::<
                    GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test,
                >::internal_new_8503c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTest_NodeWithNullInputReachableFromStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_vtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test),
    pub delete: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test),
    pub SetUp: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test),
    pub TearDown: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test),
    pub TestBody: unsafe fn(*mut GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test),
    pub Setup: unsafe fn(
        *mut GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_vtable {
        destroy: GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test::dtor,
        delete: |p0| unsafe {
            GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let start = TFGraph::NewNode(graph, CommonOperatorBuilder::Start(common, 0));
        TFGraph::SetStart(graph, start);
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(graph, CommonOperatorBuilder::Merge(common, 2), start, start);
        Node::ReplaceInput(merge, 1, std::ptr::null_mut::<Node>());
        TFGraph::SetEnd(graph, merge);
        rt::local!(table, SourcePositionTable);
        SourcePositionTable::ctor(table, graph);
        rt::local!(table2, NodeOriginTable);
        NodeOriginTable::ctor_TFGraph_ptr(table2, graph);
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            op_shl_StdoutStream_GraphAsJSON_0(t_1.live(), &AsJSON_TFGraph_ref(graph, table, table2));
        }
    }
}

pub static GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_test_info_() {
    *GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_394f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeWithNullControlReachableFromStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                83,
            ),
            unique_ptr_394f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test>,
                >(TestFactoryImpl::<
                    GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test,
                >::internal_new_fc700());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTest_NodeWithNullControlReachableFromStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_vtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test),
    pub delete: unsafe fn(*mut GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test),
    pub SetUp: unsafe fn(*mut GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test),
    pub TearDown: unsafe fn(*mut GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test),
    pub TestBody: unsafe fn(*mut GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test),
    pub Setup: unsafe fn(
        *mut GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_vtable {
        destroy: GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test::dtor,
        delete: |p0| unsafe {
            GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let start = TFGraph::NewNode(graph, CommonOperatorBuilder::Start(common, 0));
        TFGraph::SetStart(graph, start);
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), TFGraph::start(graph));
        let n3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), TFGraph::start(graph));
        let n4 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n2);
        let n5 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n2);
        let n6 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n3);
        let n7 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n3);
        let n8 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n5);
        let n9 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n5);
        let n10 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n9);
        let n11 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, dummy_operator1.p(), n9);
        let mut end_dependencies: [*mut Node; 6] = [n4, n8, n10, n11, n6, n7];
        let end =
            TFGraph::NewNode_i32(graph, dummy_operator6.p(), 6, &raw mut end_dependencies as *const *mut Node, false);
        TFGraph::SetEnd(graph, end);
        rt::local!(table, SourcePositionTable);
        SourcePositionTable::ctor(table, graph);
        rt::local!(table2, NodeOriginTable);
        NodeOriginTable::ctor_TFGraph_ptr(table2, graph);
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            op_shl_StdoutStream_GraphAsJSON_0(t_1.live(), &AsJSON_TFGraph_ref(graph, table, table2));
        }
    }
}

pub static GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_test_info_() {
    *GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_361e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeNetworkOfDummiesReachableFromEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_361e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test>,
                >(TestFactoryImpl::<
                    GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test,
                >::internal_new_edd9c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTest_NodeNetworkOfDummiesReachableFromEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_TestSourceIdAssigner_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphVisualizerTest_TestSourceIdAssigner_Test_vtable {
    pub destroy: unsafe fn(*mut GraphVisualizerTest_TestSourceIdAssigner_Test),
    pub delete: unsafe fn(*mut GraphVisualizerTest_TestSourceIdAssigner_Test),
    pub SetUp: unsafe fn(*mut GraphVisualizerTest_TestSourceIdAssigner_Test),
    pub TearDown: unsafe fn(*mut GraphVisualizerTest_TestSourceIdAssigner_Test),
    pub TestBody: unsafe fn(*mut GraphVisualizerTest_TestSourceIdAssigner_Test),
    pub Setup: unsafe fn(*mut GraphVisualizerTest_TestSourceIdAssigner_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphVisualizerTest_TestSourceIdAssigner_Test_VTABLE: rt::Const<(
    rt::VTable<GraphVisualizerTest_TestSourceIdAssigner_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphVisualizerTest_TestSourceIdAssigner_Test_vtable {
        destroy: GraphVisualizerTest_TestSourceIdAssigner_Test::dtor,
        delete: |p0| unsafe {
            GraphVisualizerTest_TestSourceIdAssigner_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphVisualizerTest_TestSourceIdAssigner_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphVisualizerTest_TestSourceIdAssigner_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GraphVisualizerTest_TestSourceIdAssigner_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let shared1 = Handle::<SharedFunctionInfo>::new();
        let shared2 = Handle::<SharedFunctionInfo>::new();
        rt::local!(assigner, SourceIdAssigner);
        SourceIdAssigner::ctor(assigner, 2);
        let _assigner = rt::guard(assigner);
        let source_id1 = SourceIdAssigner::GetIdFor(assigner, shared1);
        let source_id2 = SourceIdAssigner::GetIdFor(assigner, shared2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(source_id1, source_id2);
        rt::check!(_cmp, V8_Fatal, c"source_id1 == source_id2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(source_id1, SourceIdAssigner::GetIdAt(assigner, 0));
        rt::check!(_cmp, V8_Fatal, c"source_id1 == assigner.GetIdAt(0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(source_id2, SourceIdAssigner::GetIdAt(assigner, 1));
        rt::check!(_cmp, V8_Fatal, c"source_id2 == assigner.GetIdAt(1)");
    }
}

pub static GraphVisualizerTest_TestSourceIdAssigner_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphVisualizerTest_TestSourceIdAssigner_Test_test_info_() {
    *GraphVisualizerTest_TestSourceIdAssigner_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b075);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphVisualizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestSourceIdAssigner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-visualizer-unittest.cc".as_ptr(),
                123,
            ),
            unique_ptr_b075::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GraphVisualizerTest_TestSourceIdAssigner_Test>>(
                    TestFactoryImpl::<GraphVisualizerTest_TestSourceIdAssigner_Test>::internal_new_81537(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphVisualizerTest_TestSourceIdAssigner_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}
