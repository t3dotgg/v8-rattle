// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/diamond-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3954_c3954, make_unique_T_712, unique_ptr_0c38, unique_ptr_10a0, unique_ptr_1132, unique_ptr_1806,
    unique_ptr_2587, unique_ptr_ea90, unique_ptr_feef,
};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_2e9a3};
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::{BranchHintOf, CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{IsBranch, IsIfFalse, IsIfTrue, IsMerge, IsPhi};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_DiamondTest;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_vtable {
    pub destroy: unsafe fn(*mut DiamondTest),
    pub delete: unsafe fn(*mut DiamondTest),
    pub SetUp: unsafe fn(*mut DiamondTest),
    pub TearDown: unsafe fn(*mut DiamondTest),
    pub TestBody: unsafe fn(*mut DiamondTest),
    pub Setup: unsafe fn(*mut DiamondTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_VTABLE: rt::Const<(rt::VTable<DiamondTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTest_vtable {
        destroy: DiamondTest::dtor,
        delete: |p0| unsafe {
            DiamondTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DiamondTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 5);
        *(this as *mut *const rt::Table) = &raw const DiamondTest_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_SimpleDiamond_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_SimpleDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_SimpleDiamond_Test),
    pub delete: unsafe fn(*mut DiamondTest_SimpleDiamond_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_SimpleDiamond_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_SimpleDiamond_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_SimpleDiamond_Test),
    pub Setup: unsafe fn(*mut DiamondTest_SimpleDiamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_SimpleDiamond_Test_VTABLE: rt::Const<(rt::VTable<DiamondTest_SimpleDiamond_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTest_SimpleDiamond_Test_vtable {
            destroy: DiamondTest_SimpleDiamond_Test::dtor,
            delete: |p0| unsafe {
                DiamondTest_SimpleDiamond_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DiamondTest_SimpleDiamond_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DiamondTest_SimpleDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DiamondTest_SimpleDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p = GraphTest::Parameter(this as *mut GraphTest, 0);
        let d = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"d.branch".as_ptr(), &raw const d.branch);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), d.branch);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"d.if_true".as_ptr(), &raw const d.if_true);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), d.branch);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"d.if_false".as_ptr(), &raw const d.if_false);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsMerge(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), d.if_true);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), d.if_false);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"d.merge".as_ptr(), &raw const d.merge);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
    }
}

pub static DiamondTest_SimpleDiamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_SimpleDiamond_Test_test_info_() {
    *DiamondTest_SimpleDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_feef);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                25,
            ),
            unique_ptr_feef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DiamondTest_SimpleDiamond_Test>>(TestFactoryImpl::<
                    DiamondTest_SimpleDiamond_Test,
                >::internal_new_0b3d7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_SimpleDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondChainDiamond_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondChainDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_DiamondChainDiamond_Test),
    pub delete: unsafe fn(*mut DiamondTest_DiamondChainDiamond_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_DiamondChainDiamond_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_DiamondChainDiamond_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_DiamondChainDiamond_Test),
    pub Setup: unsafe fn(*mut DiamondTest_DiamondChainDiamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_DiamondChainDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<DiamondTest_DiamondChainDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTest_DiamondChainDiamond_Test_vtable {
        destroy: DiamondTest_DiamondChainDiamond_Test::dtor,
        delete: |p0| unsafe {
            DiamondTest_DiamondChainDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DiamondTest_DiamondChainDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DiamondTest_DiamondChainDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DiamondTest_DiamondChainDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let d0 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        Diamond::Chain_Diamond_ref(&raw mut d1, &raw const d0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p1);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_4.p(), d0.merge);
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsBranch(
                        t_9.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), p0);
                            t_10.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_11.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_11.live()
                        },
                    );
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"d0.branch".as_ptr(), &raw const d0.branch);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static DiamondTest_DiamondChainDiamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_DiamondChainDiamond_Test_test_info_() {
    *DiamondTest_DiamondChainDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1806);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondChainDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_1806::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DiamondTest_DiamondChainDiamond_Test>>(TestFactoryImpl::<
                        DiamondTest_DiamondChainDiamond_Test,
                    >::internal_new_8b307(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_DiamondChainDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondChainNode_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondChainNode_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_DiamondChainNode_Test),
    pub delete: unsafe fn(*mut DiamondTest_DiamondChainNode_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_DiamondChainNode_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_DiamondChainNode_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_DiamondChainNode_Test),
    pub Setup: unsafe fn(*mut DiamondTest_DiamondChainNode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_DiamondChainNode_Test_VTABLE: rt::Const<
    (rt::VTable<DiamondTest_DiamondChainNode_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTest_DiamondChainNode_Test_vtable {
        destroy: DiamondTest_DiamondChainNode_Test::dtor,
        delete: |p0| unsafe {
            DiamondTest_DiamondChainNode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DiamondTest_DiamondChainNode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DiamondTest_DiamondChainNode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DiamondTest_DiamondChainNode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        let other = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 0),
        );
        Diamond::Chain(&raw mut d1, other);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p1);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_4.p(), other);
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static DiamondTest_DiamondChainNode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_DiamondChainNode_Test_test_info_() {
    *DiamondTest_DiamondChainNode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1132);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondChainNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_1132::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DiamondTest_DiamondChainNode_Test>>(TestFactoryImpl::<
                    DiamondTest_DiamondChainNode_Test,
                >::internal_new_164f1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_DiamondChainNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondChainN_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondChainN_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_DiamondChainN_Test),
    pub delete: unsafe fn(*mut DiamondTest_DiamondChainN_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_DiamondChainN_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_DiamondChainN_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_DiamondChainN_Test),
    pub Setup: unsafe fn(*mut DiamondTest_DiamondChainN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_DiamondChainN_Test_VTABLE: rt::Const<(rt::VTable<DiamondTest_DiamondChainN_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTest_DiamondChainN_Test_vtable {
            destroy: DiamondTest_DiamondChainN_Test::dtor,
            delete: |p0| unsafe {
                DiamondTest_DiamondChainN_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DiamondTest_DiamondChainN_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DiamondTest_DiamondChainN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DiamondTest_DiamondChainN_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut params: [*mut Node; 5] = [
            GraphTest::Parameter(this as *mut GraphTest, 0),
            GraphTest::Parameter(this as *mut GraphTest, 1),
            GraphTest::Parameter(this as *mut GraphTest, 2),
            GraphTest::Parameter(this as *mut GraphTest, 3),
            GraphTest::Parameter(this as *mut GraphTest, 4),
        ];
        let mut d: [Diamond; 5] = [
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[0],
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[1],
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[2],
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[3],
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[4],
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
        ];
        for i in 1..5i32 {
            Diamond::Chain_Diamond_ref(
                (&raw mut d as *mut Diamond).offset(i as isize),
                (&raw mut d as *mut Diamond).offset(i.wrapping_sub(1) as isize),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                        IsBranch(
                            t_2.p(),
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                    t_3.p(),
                                    *(&raw mut params as *mut *mut Node).offset(i as isize),
                                );
                                t_3.live()
                            },
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                    t_4.p(),
                                    (*(&raw mut d as *mut Diamond).offset(i.wrapping_sub(1) as isize)).merge,
                                );
                                t_4.live()
                            },
                        );
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"d[i].branch".as_ptr(), &raw const (*(&raw mut d as *mut Diamond).offset(i as isize)).branch);
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            66,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
    }
}

pub static DiamondTest_DiamondChainN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_DiamondChainN_Test_test_info_() {
    *DiamondTest_DiamondChainN_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_10a0);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondChainN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_10a0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DiamondTest_DiamondChainN_Test>>(TestFactoryImpl::<
                    DiamondTest_DiamondChainN_Test,
                >::internal_new_aae5e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_DiamondChainN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondNested_true_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondNested_true_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_DiamondNested_true_Test),
    pub delete: unsafe fn(*mut DiamondTest_DiamondNested_true_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_DiamondNested_true_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_DiamondNested_true_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_DiamondNested_true_Test),
    pub Setup: unsafe fn(*mut DiamondTest_DiamondNested_true_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_DiamondNested_true_Test_VTABLE: rt::Const<(
    rt::VTable<DiamondTest_DiamondNested_true_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTest_DiamondNested_true_Test_vtable {
        destroy: DiamondTest_DiamondNested_true_Test::dtor,
        delete: |p0| unsafe {
            DiamondTest_DiamondNested_true_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DiamondTest_DiamondNested_true_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DiamondTest_DiamondNested_true_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DiamondTest_DiamondNested_true_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let d0 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        Diamond::Nest(&raw mut d1, &raw const d0, true);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"d0.branch".as_ptr(), &raw const d0.branch);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), d0.branch);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"d0.if_true".as_ptr(), &raw const d0.if_true);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), d0.branch);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"d0.if_false".as_ptr(), &raw const d0.if_false);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsMerge(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), d1.merge);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), d0.if_false);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"d0.merge".as_ptr(), &raw const d0.merge);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsBranch(
                        t_28.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), p1);
                            t_29.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_30.p(), d0.if_true);
                            t_30.live()
                        },
                    );
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_36, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_34.p(), {
                    IsIfTrue(t_35.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_36.p(), d1.branch);
                        t_36.live()
                    });
                    t_35.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_34.live(), c"d1.if_true".as_ptr(), &raw const d1.if_true);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_40.p(), {
                    IsIfFalse(t_41.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), d1.branch);
                        t_42.live()
                    });
                    t_41.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_40.live(), c"d1.if_false".as_ptr(), &raw const d1.if_false);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_49, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_47, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_46, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_46.p(), {
                    IsMerge(
                        t_47.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_48.p(), d1.if_true);
                            t_48.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_49.p(), d1.if_false);
                            t_49.live()
                        },
                    );
                    t_47.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_46.live(), c"d1.merge".as_ptr(), &raw const d1.merge);
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
    }
}

pub static DiamondTest_DiamondNested_true_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_DiamondNested_true_Test_test_info_() {
    *DiamondTest_DiamondNested_true_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3954_c3954);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondNested_true".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                71,
            ),
            __Cr_unique_ptr_3954_c3954::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DiamondTest_DiamondNested_true_Test>>(TestFactoryImpl::<
                        DiamondTest_DiamondNested_true_Test,
                    >::internal_new_d3f6f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_DiamondNested_true_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondNested_false_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondNested_false_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_DiamondNested_false_Test),
    pub delete: unsafe fn(*mut DiamondTest_DiamondNested_false_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_DiamondNested_false_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_DiamondNested_false_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_DiamondNested_false_Test),
    pub Setup: unsafe fn(*mut DiamondTest_DiamondNested_false_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_DiamondNested_false_Test_VTABLE: rt::Const<(
    rt::VTable<DiamondTest_DiamondNested_false_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTest_DiamondNested_false_Test_vtable {
        destroy: DiamondTest_DiamondNested_false_Test::dtor,
        delete: |p0| unsafe {
            DiamondTest_DiamondNested_false_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DiamondTest_DiamondNested_false_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DiamondTest_DiamondNested_false_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DiamondTest_DiamondNested_false_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let d0 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        Diamond::Nest(&raw mut d1, &raw const d0, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"d0.branch".as_ptr(), &raw const d0.branch);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), d0.branch);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"d0.if_true".as_ptr(), &raw const d0.if_true);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), d0.branch);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"d0.if_false".as_ptr(), &raw const d0.if_false);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsMerge(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), d0.if_true);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), d1.merge);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"d0.merge".as_ptr(), &raw const d0.merge);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsBranch(
                        t_28.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), p1);
                            t_29.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_30.p(), d0.if_false);
                            t_30.live()
                        },
                    );
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_36, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_34.p(), {
                    IsIfTrue(t_35.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_36.p(), d1.branch);
                        t_36.live()
                    });
                    t_35.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_34.live(), c"d1.if_true".as_ptr(), &raw const d1.if_true);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_40.p(), {
                    IsIfFalse(t_41.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), d1.branch);
                        t_42.live()
                    });
                    t_41.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_40.live(), c"d1.if_false".as_ptr(), &raw const d1.if_false);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_49, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_47, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_46, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_46.p(), {
                    IsMerge(
                        t_47.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_48.p(), d1.if_true);
                            t_48.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_49.p(), d1.if_false);
                            t_49.live()
                        },
                    );
                    t_47.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_46.live(), c"d1.merge".as_ptr(), &raw const d1.merge);
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
    }
}

pub static DiamondTest_DiamondNested_false_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_DiamondNested_false_Test_test_info_() {
    *DiamondTest_DiamondNested_false_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2587);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondNested_false".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_2587::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DiamondTest_DiamondNested_false_Test>>(TestFactoryImpl::<
                        DiamondTest_DiamondNested_false_Test,
                    >::internal_new_a52c4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_DiamondNested_false_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondPhis_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_DiamondPhis_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_DiamondPhis_Test),
    pub delete: unsafe fn(*mut DiamondTest_DiamondPhis_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_DiamondPhis_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_DiamondPhis_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_DiamondPhis_Test),
    pub Setup: unsafe fn(*mut DiamondTest_DiamondPhis_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_DiamondPhis_Test_VTABLE: rt::Const<(rt::VTable<DiamondTest_DiamondPhis_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTest_DiamondPhis_Test_vtable {
            destroy: DiamondTest_DiamondPhis_Test::dtor,
            delete: |p0| unsafe {
                DiamondTest_DiamondPhis_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DiamondTest_DiamondPhis_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DiamondTest_DiamondPhis_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) = &raw const DiamondTest_DiamondPhis_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let p2 = GraphTest::Parameter(this as *mut GraphTest, 2);
        let mut d = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        let mut types: [MachineRepresentation; 2] = [machine_representation::kTagged, machine_representation::kWord32];
        let mut i: usize = 0;
        while i < rt::len(&raw const types) {
            let phi = Diamond::Phi(&raw mut d, *(&raw mut types as *mut MachineRepresentation).add(i), p1, p2);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                        IsBranch(
                            t_2.p(),
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                                t_3.live()
                            },
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                    t_4.p(),
                                    TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                                );
                                t_4.live()
                            },
                        );
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"d.branch".as_ptr(), &raw const d.branch);
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            123,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                        IsIfTrue(t_9.p(), {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), d.branch);
                            t_10.live()
                        });
                        t_9.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"d.if_true".as_ptr(), &raw const d.if_true);
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            124,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                        IsIfFalse(t_15.p(), {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), d.branch);
                            t_16.live()
                        });
                        t_15.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"d.if_false".as_ptr(), &raw const d.if_false);
                }
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            125,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                        IsMerge(
                            t_21.p(),
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), d.if_true);
                                t_22.live()
                            },
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), d.if_false);
                                t_23.live()
                            },
                        );
                        t_21.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"d.merge".as_ptr(), &raw const d.merge);
                }
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            126,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_29, Matcher<MachineRepresentation, MachineRepresentation>);
                    rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_31, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_32, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                        IsPhi(
                            t_28.p(),
                            {
                                Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                    t_29.p(),
                                    *(&raw mut types as *mut MachineRepresentation).add(i),
                                );
                                t_29.live()
                            },
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_30.p(), p1);
                                t_30.live()
                            },
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_31.p(), p2);
                                t_31.live()
                            },
                            {
                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_32.p(), d.merge);
                                t_32.live()
                            },
                        );
                        t_28.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"phi".as_ptr(), &raw const phi);
                }
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor(
                            t_35.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            127,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static DiamondTest_DiamondPhis_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_DiamondPhis_Test_test_info_() {
    *DiamondTest_DiamondPhis_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea90);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondPhis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_ea90::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DiamondTest_DiamondPhis_Test>>(TestFactoryImpl::<
                    DiamondTest_DiamondPhis_Test,
                >::internal_new_15ffb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_DiamondPhis_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_BranchHint_Test {
    pub base: DiamondTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest_BranchHint_Test_vtable {
    pub destroy: unsafe fn(*mut DiamondTest_BranchHint_Test),
    pub delete: unsafe fn(*mut DiamondTest_BranchHint_Test),
    pub SetUp: unsafe fn(*mut DiamondTest_BranchHint_Test),
    pub TearDown: unsafe fn(*mut DiamondTest_BranchHint_Test),
    pub TestBody: unsafe fn(*mut DiamondTest_BranchHint_Test),
    pub Setup: unsafe fn(*mut DiamondTest_BranchHint_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DiamondTest_BranchHint_Test_VTABLE: rt::Const<(rt::VTable<DiamondTest_BranchHint_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTest_BranchHint_Test_vtable {
            destroy: DiamondTest_BranchHint_Test::dtor,
            delete: |p0| unsafe {
                DiamondTest_BranchHint_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DiamondTest_BranchHint_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DiamondTest_BranchHint_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DiamondTest::ctor(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) = &raw const DiamondTest_BranchHint_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let dn = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            GraphTest::Parameter(this as *mut GraphTest, 0),
            branch_hint::kNone,
            branch_semantics::kUnspecified,
        );
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(branch_hint::kNone, BranchHintOf(Node::op(dn.branch)));
        rt::check!(_cmp, V8_Fatal, c"BranchHint::kNone == BranchHintOf(dn.branch->op())");
        let dt = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            GraphTest::Parameter(this as *mut GraphTest, 0),
            branch_hint::kTrue,
            branch_semantics::kUnspecified,
        );
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(branch_hint::kTrue, BranchHintOf(Node::op(dt.branch)));
        rt::check!(_cmp, V8_Fatal, c"BranchHint::kTrue == BranchHintOf(dt.branch->op())");
        let df = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            GraphTest::Parameter(this as *mut GraphTest, 0),
            branch_hint::kFalse,
            branch_semantics::kUnspecified,
        );
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(branch_hint::kFalse, BranchHintOf(Node::op(df.branch)));
        rt::check!(_cmp, V8_Fatal, c"BranchHint::kFalse == BranchHintOf(df.branch->op())");
    }
}

pub static DiamondTest_BranchHint_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DiamondTest_BranchHint_Test_test_info_() {
    *DiamondTest_BranchHint_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c38);
        string::ctor_0(t_1.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchHint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTypeId_DiamondTest(),
            SuiteApiResolver::<DiamondTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<DiamondTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_0c38::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DiamondTest_BranchHint_Test>>(TestFactoryImpl::<
                    DiamondTest_BranchHint_Test,
                >::internal_new_b1cb3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTest_BranchHint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiamondTest::dtor(this as *mut DiamondTest); }
}
