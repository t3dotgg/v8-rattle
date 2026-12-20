// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-lowering-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_b01c};
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_lowering::SimplifiedLowering;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::Typer;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{IsIntPtrConstant, IsReturn};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SimplifiedLoweringTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::InRange_i32;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_4459, GoogleTestFixtureAdapter_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistrationWithFixture, Registration_ec22, Registration_f95d, internal_DefaultRegistrationBase_47789,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTest {
    pub base: GraphTest,
    pub num_parameters_: i32,
    pub machine_: MachineOperatorBuilder,
    pub javascript_: JSOperatorBuilder,
    pub simplified_: SimplifiedOperatorBuilder,
    pub jsgraph_: JSGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTest_vtable {
    pub destroy: unsafe fn(*mut SimplifiedLoweringTest),
    pub delete: unsafe fn(*mut SimplifiedLoweringTest),
    pub SetUp: unsafe fn(*mut SimplifiedLoweringTest),
    pub TearDown: unsafe fn(*mut SimplifiedLoweringTest),
    pub TestBody: unsafe fn(*mut SimplifiedLoweringTest),
    pub Setup: unsafe fn(*mut SimplifiedLoweringTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedLoweringTest_VTABLE: rt::Const<(rt::VTable<SimplifiedLoweringTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedLoweringTest_vtable {
            destroy: SimplifiedLoweringTest::dtor,
            delete: |p0| unsafe {
                SimplifiedLoweringTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SimplifiedLoweringTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        GraphTest::ctor(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const SimplifiedLoweringTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).num_parameters_ = num_parameters;
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        JSOperatorBuilder::ctor(
            &raw mut (*this).javascript_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        JSGraph::ctor(
            &raw mut (*this).jsgraph_,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            &raw mut (*this).javascript_,
            &raw mut (*this).simplified_,
            &raw mut (*this).machine_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SimplifiedLoweringTest_VTABLE.0.0.slots as *const rt::Table;
        JSGraph::dtor(&raw mut (*this).jsgraph_);
        GraphTest::dtor(this as *mut GraphTest);
    }

    #[inline]
    pub unsafe fn LowerGraph(this: *mut Self, node: *mut Node) {
        // Make sure we always start with an empty graph.
        TFGraph::SetStart(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Start(GraphTest::common(this as *mut GraphTest), Self::num_parameters(this)),
            ),
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            ),
        );
        // Return {node} directly, so that we can match it with
        // "IsReturn(expected)".
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::NumberConstant(GraphTest::common(this as *mut GraphTest), 0.0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            node,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        NodeProperties::MergeControlToEnd(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            ret_,
        );
        {
            // Simplified lowering needs to run w/o the typer decorator so make sure
            // the object is not live at the same time.
            rt::local!(typer, Typer);
            Typer::ctor(
                typer,
                GraphTest::broker(this as *mut GraphTest),
                <Flags<u8>>::base_new_T_a7beb(Typer::kNoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest),
            );
            let _typer = rt::guard(typer);
            Typer::Run(typer);
        }
        let linkage = Zone::internal_New_T_102_41a51::<Linkage>(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Linkage::new(Linkage::GetJSCallDescriptor(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                false,
                (*this).num_parameters_.wrapping_add(1),
                <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            )),
        );
        rt::local!(lowering, SimplifiedLowering);
        SimplifiedLowering::ctor(
            lowering,
            Self::jsgraph(this),
            GraphTest::broker(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            linkage,
            std::ptr::null_mut::<OptimizedCompilationInfo>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        SimplifiedLowering::LowerAllNodes(lowering);
    }

    #[inline]
    pub unsafe fn num_parameters(this: *const Self) -> i32 { (*this).num_parameters_ }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringFuzzTest {
    pub base_SimplifiedLoweringTest: SimplifiedLoweringTest,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringFuzzTest_vtable {
    pub destroy: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub delete: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub SetUp: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub TearDown: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub TestBody: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub Setup: unsafe fn(*mut SimplifiedLoweringFuzzTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedLoweringFuzzTest_VTABLE: rt::Const<(
    rt::VTableOf<SimplifiedLoweringFuzzTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedLoweringFuzzTest_vtable {
            destroy: SimplifiedLoweringFuzzTest::dtor,
            delete: |p0| unsafe {
                SimplifiedLoweringFuzzTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { GoogleTestFixtureAdapter_4459::SetUp(p0 as *mut GoogleTestFixtureAdapter_4459) },
            TearDown: |p0| unsafe { GoogleTestFixtureAdapter_4459::TearDown(p0 as *mut GoogleTestFixtureAdapter_4459) },
            TestBody: |p0| unsafe { GoogleTestFixtureAdapter_4459::TestBody(p0 as *mut GoogleTestFixtureAdapter_4459) },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                SimplifiedLoweringFuzzTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture))
                        as *mut SimplifiedLoweringFuzzTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedLoweringFuzzTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture))
                        as *mut SimplifiedLoweringFuzzTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedLoweringFuzzTest, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::SetUp((p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter_4459)
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::TearDown((p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter_4459)
            },
        },
    },
));

static SimplifiedLoweringFuzzTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_vtable<SimplifiedLoweringTest, GoogleTestFixtureAdapter_4459>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [1336],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_vtable::<SimplifiedLoweringTest, GoogleTestFixtureAdapter_4459> {
            destroy: GoogleTestFixtureAdapter_4459::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_4459::SetUp,
            TearDown: GoogleTestFixtureAdapter_4459::TearDown,
            TestBody: GoogleTestFixtureAdapter_4459::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [-1336, -1336, -1336],
        offset_to_top: -1336,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::SetUp(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_4459::TearDown(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_4459, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_4459,
                )
            },
        },
    },
));
pub static SimplifiedLoweringFuzzTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const SimplifiedLoweringFuzzTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const SimplifiedLoweringFuzzTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const SimplifiedLoweringFuzzTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const SimplifiedLoweringFuzzTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl SimplifiedLoweringFuzzTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, SimplifiedLoweringFuzzTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_4459::ctor_base(this as *mut GoogleTestFixtureAdapter_4459, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, SimplifiedLoweringFuzzTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_4459::dtor_base(this as *mut GoogleTestFixtureAdapter_4459, vtt.add(1));
    }
}

pub static kSmiValues: rt::Const<[i32; 13]> = rt::Const::new([
    Smi::kMinValue,
    Smi::kMinValue + 1,
    Smi::kMinValue + 2,
    -3,
    -2,
    -1,
    0,
    1,
    2,
    3,
    Smi::kMaxValue - 2,
    Smi::kMaxValue - 1,
    Smi::kMaxValue,
]);

impl SimplifiedLoweringTest {
    pub unsafe fn SmiConstantToIntPtrConstantP(this: *mut Self, x: i32) {
        Self::LowerGraph(this, JSGraph::ConstantNoHole(Self::jsgraph(this), x as f64));
        let smi = base_bit_cast_T_144_2b5b3::<Tagged_Smi, isize>(&Smi::FromInt(x));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsReturn(
                        t_2.p(),
                        {
                            IsIntPtrConstant(t_3.p(), smi);
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), GraphTest::start(this as *mut GraphTest));
                            t_4.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_5.p(), GraphTest::start(this as *mut GraphTest));
                            t_5.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"graph()->end()->InputAt(1)".as_ptr(), &Node::InputAt(TFGraph::end(GraphTest::graph(this as *mut GraphTest)), 1));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test {
    pub base: SimplifiedLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_vtable {
        destroy: SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedLoweringTest::ctor(this as *mut SimplifiedLoweringTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for x in rt::values_in(kSmiValues.p()) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_95, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_95,
                            c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                            95,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_95 = rt::guard(gtest_trace_95);
                    while !x_done {
                        SimplifiedLoweringTest::SmiConstantToIntPtrConstantP(this as *mut SimplifiedLoweringTest, x);
                        x_done = true;
                    }
                }
            }
        }
    }
}

pub static SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_test_info_() {
    *SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b01c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmiConstantToIntPtrConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTypeId_SimplifiedLoweringTest(),
            SuiteApiResolver::<SimplifiedLoweringTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<SimplifiedLoweringTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_b01c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test>>(
                    TestFactoryImpl::<SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test>::internal_new_ab79d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedLoweringTest_SmiConstantToIntPtrConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimplifiedLoweringTest::dtor(this as *mut SimplifiedLoweringTest); }
}

pub static fuzztest_reg___SimplifiedLoweringFuzzTest___SmiConstantToIntPtrConstantP: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SimplifiedLoweringFuzzTest___SmiConstantToIntPtrConstantP() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_ec22);
        rt::temp!(t_6, InRangeImpl<i32>);
        rt::temp!(t_1, Registration_f95d);
        *RegistrationToken::op_assign_163a(&mut RegistrationToken { _empty: 0 }, {
            Registration_ec22::WithDomains_InRangeImpl_i32(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<SimplifiedLoweringFuzzTest, internal_DefaultRegistrationBase_47789<i32>>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"SimplifiedLoweringFuzzTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"SmiConstantToIntPtrConstantP".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        98,
                        rt::MemberFn::new(
                            SimplifiedLoweringTest::SmiConstantToIntPtrConstantP
                                as unsafe fn(*mut SimplifiedLoweringTest, i32),
                        ),
                    );
                    t_2.live()
                },
                {
                    InRange_i32(t_6.p(), Smi::kMinValue, Smi::kMaxValue);
                    t_6.live()
                },
            );
            t_1.live()
        })
    };
}
