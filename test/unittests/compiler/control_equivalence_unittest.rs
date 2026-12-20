// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/control-equivalence-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2ef9_52ef9, __Cr_unique_ptr_39f7_439f7, __Cr_unique_ptr_a25e_ca25e, make_unique_T_712,
    unique_ptr_0098, unique_ptr_0166, unique_ptr_1a5c, unique_ptr_83f6, unique_ptr_ea6a, unique_ptr_f0a2,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_equivalence::ControlEquivalence;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::AsJSON_TFGraph_ref;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::lib::__ostream::basic_ostream::op_shl_StdoutStream_GraphAsJSON_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ControlEquivalenceTest;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest {
    pub base: GraphTest,
    pub all_nodes_: ZoneVector<*mut Node>,
    pub classes_: ZoneVector<usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest),
    pub delete: unsafe fn(*mut ControlEquivalenceTest),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_VTABLE: rt::Const<(rt::VTable<ControlEquivalenceTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlEquivalenceTest_vtable {
            destroy: ControlEquivalenceTest::dtor,
            delete: |p0| unsafe {
                ControlEquivalenceTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ControlEquivalenceTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const ControlEquivalenceTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).all_nodes_ =
            ZoneVector::<*mut Node>::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        (*this).classes_ =
            ZoneVector::<usize>::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        Self::Store(this, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
    }

    #[inline]
    pub unsafe fn ComputeEquivalence(this: *mut Self, end_node: *mut Node) {
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                end_node,
            ),
        );
        if (*v8_flags.p()).trace_turbo.to_bool() {
            rt::local!(table, SourcePositionTable);
            SourcePositionTable::ctor(table, GraphTest::graph(this as *mut GraphTest));
            rt::local!(table2, NodeOriginTable);
            NodeOriginTable::ctor_TFGraph_ptr(table2, GraphTest::graph(this as *mut GraphTest));
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_GraphAsJSON_0(
                    t_1.live(),
                    &AsJSON_TFGraph_ref(GraphTest::graph(this as *mut GraphTest), table, table2),
                );
            }
        }
        let mut equivalence = ControlEquivalence::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
        );
        ControlEquivalence::Run(&raw mut equivalence, end_node);
        ZoneVector::<usize>::internal_resize_usize_448f7(
            &raw mut (*this).classes_,
            TFGraph::NodeCount(GraphTest::graph(this as *mut GraphTest)),
        );
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).all_nodes_),
            ZoneVector::<*mut Node>::end(&raw mut (*this).all_nodes_),
        ) {
            *ZoneVector::<usize>::op_index(&raw mut (*this).classes_, Node::id(node) as usize) =
                ControlEquivalence::ClassOf(&raw mut equivalence, node);
        }
    }

    #[inline]
    pub unsafe fn IsEquivalenceClass(this: *mut Self, length: usize, nodes: *mut *mut Node) -> bool {
        rt::local!(in_class, BitVector);
        BitVector::ctor_i32(
            in_class,
            TFGraph::NodeCount(GraphTest::graph(this as *mut GraphTest)) as i32,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let expected_class =
            *ZoneVector::<usize>::op_index(&raw mut (*this).classes_, Node::id(*nodes.add(0)) as usize);
        for i in 0..length {
            BitVector::Add(in_class, Node::id(*nodes.add(i)) as i32);
        }
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).all_nodes_),
            ZoneVector::<*mut Node>::end(&raw mut (*this).all_nodes_),
        ) {
            if BitVector::Contains(in_class, Node::id(node) as i32) {
                if *ZoneVector::<usize>::op_index(&raw mut (*this).classes_, Node::id(node) as usize) != expected_class
                {
                    return false;
                }
            } else if *ZoneVector::<usize>::op_index(&raw mut (*this).classes_, Node::id(node) as usize)
                == expected_class
            {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut Node { GraphTest::NumberConstant(this as *mut GraphTest, 0.0) }

    #[inline]
    pub unsafe fn Branch(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::Store(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                Self::Value(this),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn IfTrue(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::Store(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn IfFalse(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::Store(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn Merge1(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::Store(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 1),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn Merge2(this: *mut Self, control1: *mut Node, control2: *mut Node) -> *mut Node {
        Self::Store(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                control1,
                control2,
            ),
        )
    }

    #[inline]
    pub unsafe fn Loop2(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::Store(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
                control,
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn Store(this: *mut Self, node: *mut Node) -> *mut Node {
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).all_nodes_, &raw const node);
        node
    }
}

// -----------------------------------------------------------------------------
// Test cases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Empty1_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Empty1_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Empty1_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Empty1_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Empty1_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Empty1_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Empty1_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Empty1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Empty1_Test_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTest_Empty1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Empty1_Test_vtable {
        destroy: ControlEquivalenceTest_Empty1_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Empty1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Empty1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Empty1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Empty1_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Test cases.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, start);
        let mut n: [*mut Node; 1] = [start];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n),
                    &raw mut n as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Empty1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Empty1_Test_test_info_() {
    *ControlEquivalenceTest_Empty1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_83f6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_83f6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Empty1_Test>>(TestFactoryImpl::<
                    ControlEquivalenceTest_Empty1_Test,
                >::internal_new_ceb2a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Empty1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Empty2_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Empty2_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Empty2_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Empty2_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Empty2_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Empty2_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Empty2_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Empty2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Empty2_Test_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTest_Empty2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Empty2_Test_vtable {
        destroy: ControlEquivalenceTest_Empty2_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Empty2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Empty2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Empty2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Empty2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let merge1 = ControlEquivalenceTest::Merge1(this as *mut ControlEquivalenceTest, start);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, merge1);
        let mut n: [*mut Node; 2] = [start, merge1];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n),
                    &raw mut n as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Empty2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Empty2_Test_test_info_() {
    *ControlEquivalenceTest_Empty2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_39f7_439f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                115,
            ),
            __Cr_unique_ptr_39f7_439f7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Empty2_Test>>(TestFactoryImpl::<
                    ControlEquivalenceTest_Empty2_Test,
                >::internal_new_70d79(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Empty2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Diamond1_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Diamond1_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Diamond1_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Diamond1_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Diamond1_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Diamond1_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Diamond1_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Diamond1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Diamond1_Test_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTest_Diamond1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Diamond1_Test_vtable {
        destroy: ControlEquivalenceTest_Diamond1_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Diamond1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Diamond1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Diamond1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Diamond1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, start);
        let t = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b);
        let f = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b);
        let m = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t, f);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, m);
        {
            let mut n: [*mut Node; 3] = [b, m, start];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            132,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        {
            let mut n_2: [*mut Node; 1] = [f];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_2),
                        &raw mut n_2 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            133,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
        }
        let mut n_3: [*mut Node; 1] = [t];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n_3),
                    &raw mut n_3 as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Diamond1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Diamond1_Test_test_info_() {
    *ControlEquivalenceTest_Diamond1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a5c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Diamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_1a5c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Diamond1_Test>>(TestFactoryImpl::<
                        ControlEquivalenceTest_Diamond1_Test,
                    >::internal_new_d4f38(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Diamond1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Diamond2_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Diamond2_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Diamond2_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Diamond2_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Diamond2_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Diamond2_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Diamond2_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Diamond2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Diamond2_Test_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTest_Diamond2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Diamond2_Test_vtable {
        destroy: ControlEquivalenceTest_Diamond2_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Diamond2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Diamond2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Diamond2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Diamond2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b1);
        let b2 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, f1);
        let t2 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b2);
        let m2 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t2, f2);
        let m1 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t1, m2);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, m1);
        {
            let mut n: [*mut Node; 3] = [b1, m1, start];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            150,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        {
            let mut n_2: [*mut Node; 1] = [t1];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_2),
                        &raw mut n_2 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            151,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
        }
        {
            let mut n_3: [*mut Node; 3] = [f1, b2, m2];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_3),
                        &raw mut n_3 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            152,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                    return;
                }
            }
        }
        {
            let mut n_4: [*mut Node; 1] = [t2];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_4),
                        &raw mut n_4 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, basic_string<i8>);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            153,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                    return;
                }
            }
        }
        let mut n_5: [*mut Node; 1] = [f2];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n_5),
                    &raw mut n_5 as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Diamond2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Diamond2_Test_test_info_() {
    *ControlEquivalenceTest_Diamond2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Diamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                138,
            ),
            unique_ptr_f0a2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Diamond2_Test>>(TestFactoryImpl::<
                        ControlEquivalenceTest_Diamond2_Test,
                    >::internal_new_a78f2(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Diamond2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Diamond3_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Diamond3_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Diamond3_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Diamond3_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Diamond3_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Diamond3_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Diamond3_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Diamond3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Diamond3_Test_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTest_Diamond3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Diamond3_Test_vtable {
        destroy: ControlEquivalenceTest_Diamond3_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Diamond3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Diamond3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Diamond3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Diamond3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b1);
        let m1 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t1, f1);
        let b2 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, m1);
        let t2 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b2);
        let m2 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t2, f2);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, m2);
        {
            let mut n: [*mut Node; 5] = [b1, m1, b2, m2, start];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            170,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        {
            let mut n_2: [*mut Node; 1] = [t1];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_2),
                        &raw mut n_2 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            171,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
        }
        {
            let mut n_3: [*mut Node; 1] = [f1];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_3),
                        &raw mut n_3 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            172,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                    return;
                }
            }
        }
        {
            let mut n_4: [*mut Node; 1] = [t2];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_4),
                        &raw mut n_4 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, basic_string<i8>);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            173,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                    return;
                }
            }
        }
        let mut n_5: [*mut Node; 1] = [f2];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n_5),
                    &raw mut n_5 as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Diamond3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Diamond3_Test_test_info_() {
    *ControlEquivalenceTest_Diamond3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a25e_ca25e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Diamond3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                158,
            ),
            __Cr_unique_ptr_a25e_ca25e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Diamond3_Test>>(TestFactoryImpl::<
                        ControlEquivalenceTest_Diamond3_Test,
                    >::internal_new_b91fc(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Diamond3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Switch1_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Switch1_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Switch1_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Switch1_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Switch1_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Switch1_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Switch1_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Switch1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Switch1_Test_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTest_Switch1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Switch1_Test_vtable {
        destroy: ControlEquivalenceTest_Switch1_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Switch1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Switch1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Switch1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Switch1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b1);
        let b2 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, f1);
        let t2 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b2);
        let b3 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, f2);
        let t3 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b3);
        let f3 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b3);
        let m1 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t1, t2);
        let m2 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, m1, t3);
        let m3 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, m2, f3);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, m3);
        {
            let mut n: [*mut Node; 3] = [b1, m3, start];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            194,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        {
            let mut n_2: [*mut Node; 1] = [t1];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_2),
                        &raw mut n_2 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            195,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
        }
        {
            let mut n_3: [*mut Node; 2] = [f1, b2];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_3),
                        &raw mut n_3 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            196,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                    return;
                }
            }
        }
        {
            let mut n_4: [*mut Node; 1] = [t2];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_4),
                        &raw mut n_4 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, basic_string<i8>);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            197,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                    return;
                }
            }
        }
        {
            let mut n_5: [*mut Node; 2] = [f2, b3];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_5),
                        &raw mut n_5 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, basic_string<i8>);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            198,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                    return;
                }
            }
        }
        {
            let mut n_6: [*mut Node; 1] = [t3];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_6),
                        &raw mut n_6 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, basic_string<i8>);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            199,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                    return;
                }
            }
        }
        {
            let mut n_7: [*mut Node; 1] = [f3];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_7),
                        &raw mut n_7 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            200,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                    return;
                }
            }
        }
        {
            let mut n_8: [*mut Node; 1] = [m1];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_8),
                        &raw mut n_8 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_32, basic_string<i8>);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_31.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            201,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_32.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_32.live()
                            }),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                    return;
                }
            }
        }
        let mut n_9: [*mut Node; 1] = [m2];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n_9),
                    &raw mut n_9 as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Switch1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Switch1_Test_test_info_() {
    *ControlEquivalenceTest_Switch1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ef9_52ef9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Switch1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                178,
            ),
            __Cr_unique_ptr_2ef9_52ef9::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Switch1_Test>>(TestFactoryImpl::<
                        ControlEquivalenceTest_Switch1_Test,
                    >::internal_new_88977(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Switch1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Loop1_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Loop1_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Loop1_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Loop1_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Loop1_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Loop1_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Loop1_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Loop1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Loop1_Test_VTABLE: rt::Const<
    (rt::VTable<ControlEquivalenceTest_Loop1_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Loop1_Test_vtable {
        destroy: ControlEquivalenceTest_Loop1_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Loop1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Loop1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Loop1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Loop1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let l = ControlEquivalenceTest::Loop2(this as *mut ControlEquivalenceTest, start);
        Node::ReplaceInput(l, 1, l);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, l);
        {
            let mut n: [*mut Node; 1] = [start];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            212,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        let mut n_2: [*mut Node; 1] = [l];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n_2),
                    &raw mut n_2 as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Loop1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Loop1_Test_test_info_() {
    *ControlEquivalenceTest_Loop1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea6a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Loop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_ea6a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Loop1_Test>>(TestFactoryImpl::<
                    ControlEquivalenceTest_Loop1_Test,
                >::internal_new_b72f2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Loop1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Loop2_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Loop2_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Loop2_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Loop2_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Loop2_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Loop2_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Loop2_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Loop2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Loop2_Test_VTABLE: rt::Const<
    (rt::VTable<ControlEquivalenceTest_Loop2_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Loop2_Test_vtable {
        destroy: ControlEquivalenceTest_Loop2_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Loop2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Loop2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Loop2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Loop2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let l = ControlEquivalenceTest::Loop2(this as *mut ControlEquivalenceTest, start);
        let b = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, l);
        let t = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b);
        let f = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b);
        Node::ReplaceInput(l, 1, t);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, f);
        {
            let mut n: [*mut Node; 2] = [f, start];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            226,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        {
            let mut n_2: [*mut Node; 1] = [t];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_2),
                        &raw mut n_2 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            227,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
        }
        let mut n_3: [*mut Node; 2] = [l, b];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n_3),
                    &raw mut n_3 as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Loop2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Loop2_Test_test_info_() {
    *ControlEquivalenceTest_Loop2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0166);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Loop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTypeId_ControlEquivalenceTest(),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                217,
            ),
            unique_ptr_0166::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Loop2_Test>>(TestFactoryImpl::<
                    ControlEquivalenceTest_Loop2_Test,
                >::internal_new_fdea3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTest_Loop2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Irreducible_Test {
    pub base: ControlEquivalenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest_Irreducible_Test_vtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest_Irreducible_Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTest_Irreducible_Test),
    pub SetUp: unsafe fn(*mut ControlEquivalenceTest_Irreducible_Test),
    pub TearDown: unsafe fn(*mut ControlEquivalenceTest_Irreducible_Test),
    pub TestBody: unsafe fn(*mut ControlEquivalenceTest_Irreducible_Test),
    pub Setup: unsafe fn(*mut ControlEquivalenceTest_Irreducible_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlEquivalenceTest_Irreducible_Test_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTest_Irreducible_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTest_Irreducible_Test_vtable {
        destroy: ControlEquivalenceTest_Irreducible_Test::dtor,
        delete: |p0| unsafe {
            ControlEquivalenceTest_Irreducible_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ControlEquivalenceTest_Irreducible_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlEquivalenceTest_Irreducible_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlEquivalenceTest::ctor(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlEquivalenceTest_Irreducible_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b1);
        let lp = ControlEquivalenceTest::Loop2(this as *mut ControlEquivalenceTest, f1);
        let m1 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t1, lp);
        let b2 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, m1);
        let t2 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b2);
        let m2 = ControlEquivalenceTest::Merge2(this as *mut ControlEquivalenceTest, t2, f2);
        let b3 = ControlEquivalenceTest::Branch(this as *mut ControlEquivalenceTest, m2);
        let t3 = ControlEquivalenceTest::IfTrue(this as *mut ControlEquivalenceTest, b3);
        let f3 = ControlEquivalenceTest::IfFalse(this as *mut ControlEquivalenceTest, b3);
        Node::ReplaceInput(lp, 1, f3);
        ControlEquivalenceTest::ComputeEquivalence(this as *mut ControlEquivalenceTest, t3);
        {
            let mut n: [*mut Node; 3] = [b1, t3, start];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            249,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        {
            let mut n_2: [*mut Node; 1] = [t1];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_2),
                        &raw mut n_2 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            250,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
        }
        {
            let mut n_3: [*mut Node; 1] = [f1];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_3),
                        &raw mut n_3 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            251,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                    return;
                }
            }
        }
        {
            let mut n_4: [*mut Node; 4] = [m1, b2, m2, b3];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_4),
                        &raw mut n_4 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, basic_string<i8>);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            252,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                    return;
                }
            }
        }
        {
            let mut n_5: [*mut Node; 1] = [t2];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_5),
                        &raw mut n_5 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, basic_string<i8>);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            253,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                    return;
                }
            }
        }
        {
            let mut n_6: [*mut Node; 1] = [f2];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_6),
                        &raw mut n_6 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, basic_string<i8>);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            254,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                    return;
                }
            }
        }
        {
            let mut n_7: [*mut Node; 1] = [f3];
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n_7),
                        &raw mut n_7 as *mut *mut Node,
                    )),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            255,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                    return;
                }
            }
        }
        let mut n_8: [*mut Node; 1] = [lp];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ControlEquivalenceTest::IsEquivalenceClass(
                    this as *mut ControlEquivalenceTest,
                    rt::len(&raw const n_8),
                    &raw mut n_8 as *mut *mut Node,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        256,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
    }
}

pub static ControlEquivalenceTest_Irreducible_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlEquivalenceTest_Irreducible_Test_test_info_() {
    *ControlEquivalenceTest_Irreducible_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0098);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Irreducible".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        232,
                    );
                    t_2.live()
                },
                GetTypeId_ControlEquivalenceTest(),
                SuiteApiResolver::<ControlEquivalenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    232,
                ),
                SuiteApiResolver::<ControlEquivalenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    232,
                ),
                unique_ptr_0098::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlEquivalenceTest_Irreducible_Test>>(
                        TestFactoryImpl::<ControlEquivalenceTest_Irreducible_Test>::internal_new_9b03f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ControlEquivalenceTest_Irreducible_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlEquivalenceTest::dtor(this as *mut ControlEquivalenceTest); }
}
