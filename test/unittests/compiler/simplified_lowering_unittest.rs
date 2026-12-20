// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-lowering-unittest.cc

use crate::lib::memory::{
    Construct, Delete, UniquePtrSimplifiedLoweringTestSmiConstantToIntPtrConstantTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::{TupleInRangeImpl, tuple_1_3};
use crate::src::base::flags::Flags;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_lowering::SimplifiedLowering;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{is_int_ptr_constant, is_return};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_simplified_lowering_test;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::fuzztest::src::fuzztest::domain_core::in_range;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    Destroy, GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase1, Registration, RegistrationDefaultRegistrationBase, RegistrationWithDomainsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplMatcher, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTest {
    pub base: GraphTest,
    pub num_parameters: i32,
    pub machine: MachineOperatorBuilder,
    pub javascript: JSOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub jsgraph: JSGraph,
}

impl SimplifiedLoweringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        GraphTest::construct(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = rt::table!(SIMPLIFIED_LOWERING_TEST_VTABLE);
        (*this).num_parameters = num_parameters;
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        JSOperatorBuilder::construct(
            &raw mut (*this).javascript,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        JSGraph::construct(
            &raw mut (*this).jsgraph,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            &raw mut (*this).javascript,
            &raw mut (*this).simplified,
            &raw mut (*this).machine,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(SIMPLIFIED_LOWERING_TEST_VTABLE);
        JSGraph::destroy(&raw mut (*this).jsgraph);
        GraphTest::destroy(this as *mut GraphTest);
    }

    #[inline]
    pub unsafe fn lower_graph(this: *mut Self, node: *mut Node) {
        // Make sure we always start with an empty graph.
        TFGraph::set_start(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::start(GraphTest::common(this as *mut GraphTest), Self::num_parameters(this)),
            ),
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            ),
        );
        // Return {node} directly, so that we can match it with
        // "IsReturn(expected)".
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::number_constant(GraphTest::common(this as *mut GraphTest), 0.0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            node,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        NodeProperties::merge_control_to_end(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            ret_,
        );
        {
            // Simplified lowering needs to run w/o the typer decorator so make sure
            // the object is not live at the same time.
            rt::object!(
                typer = Typer::construct(
                    GraphTest::broker(this as *mut GraphTest),
                    <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                    GraphTest::graph(this as *mut GraphTest),
                    GraphTest::tick_counter(this as *mut GraphTest)
                )
            );
            Typer::run(typer);
        }
        let linkage = Zone::make::<Linkage>(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Linkage::new(Linkage::get_js_call_descriptor(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                false,
                (*this).num_parameters.wrapping_add(1),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            )),
        );
        rt::local!(
            lowering = SimplifiedLowering::construct(
                Self::jsgraph(this),
                GraphTest::broker(this as *mut GraphTest),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                GraphTest::source_positions(this as *mut GraphTest),
                GraphTest::node_origins(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest),
                linkage,
                std::ptr::null_mut::<OptimizedCompilationInfo>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        SimplifiedLowering::lower_all_nodes(lowering);
    }

    #[inline]
    pub unsafe fn num_parameters(this: *const Self) -> i32 { (*this).num_parameters }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedLoweringTest),
    pub delete: unsafe fn(*mut SimplifiedLoweringTest),
    pub set_up: unsafe fn(*mut SimplifiedLoweringTest),
    pub tear_down: unsafe fn(*mut SimplifiedLoweringTest),
    pub test_body: unsafe fn(*mut SimplifiedLoweringTest),
    pub setup: unsafe fn(*mut SimplifiedLoweringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_LOWERING_TEST_VTABLE: rt::Const<(rt::VTable<SimplifiedLoweringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedLoweringTestVtable {
            destroy: SimplifiedLoweringTest::destroy,
            delete: |p0| unsafe {
                SimplifiedLoweringTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(SimplifiedLoweringTest as Destroy: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringFuzzTest {
    pub base_fixture: SimplifiedLoweringTest,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl SimplifiedLoweringFuzzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, SIMPLIFIED_LOWERING_FUZZ_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::construct_base_simplified_lowering_test(
            this as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SimplifiedLoweringFuzzTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, SIMPLIFIED_LOWERING_FUZZ_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy_base(
            this as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
            vtt.add(1),
        );
    }
}

rt::forward!(SimplifiedLoweringFuzzTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(SimplifiedLoweringFuzzTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringFuzzTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub delete: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub set_up: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub tear_down: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub test_body: unsafe fn(*mut SimplifiedLoweringFuzzTest),
    pub setup: unsafe fn(*mut SimplifiedLoweringFuzzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTableOf<SimplifiedLoweringFuzzTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedLoweringFuzzTestVtable {
            destroy: SimplifiedLoweringFuzzTest::destroy,
            delete: |p0| unsafe {
                SimplifiedLoweringFuzzTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                SimplifiedLoweringFuzzTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type))
                        as *mut SimplifiedLoweringFuzzTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedLoweringFuzzTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type))
                        as *mut SimplifiedLoweringFuzzTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up(
                    (p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down(
                    (p0 as *mut u8).sub(1336) as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>
                )
            },
        },
    },
));

static SIMPLIFIED_LOWERING_FUZZ_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [1336],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest> {
            destroy: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up,
            tear_down: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down,
            test_body: GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-1336, -1336, -1336],
        offset_to_top: -1336,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>,
                )
            },
        },
    },
));
pub static SIMPLIFIED_LOWERING_FUZZ_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE),
    rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTT_TABLES),
    rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTT_TABLES, 1),
    rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE, 1),
]);

pub static SMI_VALUES: rt::Const<[i32; 13]> = rt::Const::new([
    Smi::MIN_VALUE,
    Smi::MIN_VALUE + 1,
    Smi::MIN_VALUE + 2,
    -3,
    -2,
    -1,
    0,
    1,
    2,
    3,
    Smi::MAX_VALUE - 2,
    Smi::MAX_VALUE - 1,
    Smi::MAX_VALUE,
]);

impl SimplifiedLoweringTest {
    pub unsafe fn smi_constant_to_int_ptr_constant_p(this: *mut Self, x: i32) {
        Self::lower_graph(this, JSGraph::constant_no_hole(Self::jsgraph(this), x as f64));
        let smi = bit_cast::<TaggedSmi, isize>(&Smi::from_int(x));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_return(
                        t_2.p(),
                        {
                            is_int_ptr_constant(t.p(), smi);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_3.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>,
                >(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"graph()->end()->InputAt(1)".as_ptr(),
                    &Node::input_at(TFGraph::end(GraphTest::graph(this as *mut GraphTest)), 1),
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
                        c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTestSmiConstantToIntPtrConstantTest {
    pub base: SimplifiedLoweringTest,
}

impl SimplifiedLoweringTestSmiConstantToIntPtrConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for x in rt::values_in(SMI_VALUES.p()) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                            95,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        SimplifiedLoweringTest::smi_constant_to_int_ptr_constant_p(
                            this as *mut SimplifiedLoweringTest,
                            x,
                        );
                        x_done = true;
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SimplifiedLoweringTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SmiConstantToIntPtrConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                94,
            ))
            .0,
            get_type_id_simplified_lowering_test(),
            SuiteApiResolver::<SimplifiedLoweringTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<SimplifiedLoweringTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrSimplifiedLoweringTestSmiConstantToIntPtrConstantTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SimplifiedLoweringTestSmiConstantToIntPtrConstantTest>,
                    UniquePtrSimplifiedLoweringTestSmiConstantToIntPtrConstantTest,
                >(TestFactoryImpl::<
                    SimplifiedLoweringTestSmiConstantToIntPtrConstantTest,
                >::new_simplified_lowering_test_smi_constant_to_int_ptr_constant_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedLoweringTestSmiConstantToIntPtrConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedLoweringTest::construct(this as *mut SimplifiedLoweringTest, 1);
        *(this as *mut *const rt::Table) =
            rt::table!(SIMPLIFIED_LOWERING_TEST_SMI_CONSTANT_TO_INT_PTR_CONSTANT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimplifiedLoweringTest::destroy(this as *mut SimplifiedLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTestSmiConstantToIntPtrConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedLoweringTestSmiConstantToIntPtrConstantTest),
    pub delete: unsafe fn(*mut SimplifiedLoweringTestSmiConstantToIntPtrConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedLoweringTestSmiConstantToIntPtrConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedLoweringTestSmiConstantToIntPtrConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedLoweringTestSmiConstantToIntPtrConstantTest),
    pub setup:
        unsafe fn(*mut SimplifiedLoweringTestSmiConstantToIntPtrConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_LOWERING_TEST_SMI_CONSTANT_TO_INT_PTR_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedLoweringTestSmiConstantToIntPtrConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedLoweringTestSmiConstantToIntPtrConstantTestVtable {
        destroy: SimplifiedLoweringTestSmiConstantToIntPtrConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedLoweringTestSmiConstantToIntPtrConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedLoweringTestSmiConstantToIntPtrConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static FUZZTEST_REG_SIMPLIFIED_LOWERING_FUZZ_TEST_SMI_CONSTANT_TO_INT_PTR_CONSTANT_P: rt::Global<
    RegistrationToken,
> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_simplified_lowering_fuzz_test_smi_constant_to_int_ptr_constant_p() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<SimplifiedLoweringFuzzTest, rt::MemberFn, DefaultRegistrationBase1<i32>>);
        rt::temp!(t_3, InRangeImpl<i32>);
        rt::temp!(t_6, Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_3>>);
        *RegistrationToken::assign_i32_registration_with_domains_base(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<
                SimplifiedLoweringFuzzTest,
                rt::MemberFn,
                DefaultRegistrationBase1<i32>,
            >::with_domains_move::<tuple_1_3, InRangeImpl<i32>, tuple_1_3, TupleInRangeImpl<InRangeImpl<i32>>>(
                t_6.p(),
                {
                    get_registration_with_fixture::<SimplifiedLoweringFuzzTest, DefaultRegistrationBase1<i32>>(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"SimplifiedLoweringFuzzTest".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_4.p() =
                                string::with_s(c"SmiConstantToIntPtrConstantP".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            *t_5.p() = string::with_s(
                                c"../../test/unittests/compiler/simplified-lowering-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        98,
                        rt::MemberFn::new(
                            SimplifiedLoweringTest::smi_constant_to_int_ptr_constant_p
                                as unsafe fn(*mut SimplifiedLoweringTest, i32),
                        ),
                    );
                    t_2.live()
                },
                {
                    in_range::<i32>(t_3.p(), Smi::MIN_VALUE, Smi::MAX_VALUE);
                    t_3.live()
                },
            );
            t_6.live()
        })
    };
}
