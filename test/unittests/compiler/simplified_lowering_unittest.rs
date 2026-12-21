// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-lowering-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrSimplifiedLoweringTestSmiConstantToIntPtrConstantTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::tuple::{TupleInRangeImpl, tuple_1_2};
use crate::src::base::flags::Flags;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_lowering::SimplifiedLowering;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::objects::smi::Smi;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{is_int_ptr_constant, is_return};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_simplified_lowering_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::fuzztest::src::fuzztest::domain_core::in_range;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase1, Registration, RegistrationDefaultRegistrationBase, RegistrationWithDomainsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(SimplifiedLoweringTest, base: GraphTest);

impl SimplifiedLoweringTest {
    #[inline]
    pub unsafe fn construct(&self, num_parameters: i32) {
        GraphTest::construct(self, num_parameters);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SIMPLIFIED_LOWERING_TEST_VTABLE));
        self.m().num_parameters = num_parameters;
        self.machine.construct(
            self.zone(),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        self.javascript.construct(self.zone());
        self.simplified.construct(self.zone());
        self.jsgraph.construct(
            TestWithNativeContext::isolate(self),
            self.graph(),
            self.common(),
            self.javascript.p(),
            self.simplified.p(),
            self.machine.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SIMPLIFIED_LOWERING_TEST_VTABLE));
        self.jsgraph.destroy();
        GraphTest::destroy(self);
    }

    #[inline]
    pub unsafe fn lower_graph(&self, node: Ptr<Node>) {
        // Make sure we always start with an empty graph.
        self.graph().set_start(self.graph().new_node_2(self.common().start(self.num_parameters())));
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), self.graph().start()));
        // Return {node} directly, so that we can match it with
        // "IsReturn(expected)".
        let zero = self.graph().new_node_2(self.common().number_constant(0.0));
        let ret_ = self.graph().new_node_with_4_nodes(
            self.common().return_(1),
            zero,
            node,
            self.graph().start(),
            self.graph().start(),
        );
        NodeProperties::merge_control_to_end(self.graph(), self.common(), ret_);
        {
            // Simplified lowering needs to run w/o the typer decorator so make sure
            // the object is not live at the same time.
            rt::object!(
                typer = Typer::construct(
                    self.broker(),
                    <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                    self.graph(),
                    self.tick_counter()
                )
            );
            typer.run();
        }
        let linkage = self.zone().make(Linkage::new(Linkage::get_js_call_descriptor(
            self.zone(),
            false,
            self.num_parameters.wrapping_add(1),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        )));
        rt::local!(
            lowering = SimplifiedLowering::construct(
                self.jsgraph(),
                self.broker(),
                self.zone(),
                self.source_positions(),
                self.node_origins(),
                self.tick_counter(),
                linkage,
                Ptr::null(),
                Ptr::null()
            )
        );
        lowering.lower_all_nodes();
    }

    pub unsafe fn smi_constant_to_int_ptr_constant_p_plain(p0: *mut Self, p1: i32) {
        (*p0).smi_constant_to_int_ptr_constant_p(p1)
    }

    #[inline]
    pub unsafe fn num_parameters(&self) -> i32 { self.num_parameters }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph.p() }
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
        type_info: ptr::null(),
        slots: SimplifiedLoweringTestVtable {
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
pub struct SimplifiedLoweringFuzzTest {
    pub base_fixture: SimplifiedLoweringTest,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(SimplifiedLoweringFuzzTest, base_fixture: SimplifiedLoweringTest);

impl SimplifiedLoweringFuzzTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(SIMPLIFIED_LOWERING_FUZZ_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SimplifiedLoweringFuzzTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(SIMPLIFIED_LOWERING_FUZZ_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>().destroy_base(vtt.add(1));
    }
}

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
        type_info: ptr::null(),
        slots: SimplifiedLoweringFuzzTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>).set_up() },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>).tear_down()
            },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut GoogleTestFixtureAdapter<SimplifiedLoweringTest>).test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type))
                    .cast::<SimplifiedLoweringFuzzTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type))
                    .cast::<SimplifiedLoweringFuzzTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SimplifiedLoweringFuzzTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(1336).cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(1336).cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>().tear_down()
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
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [-1336, -1336, -1336],
        offset_to_top: -1336,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<SimplifiedLoweringTest>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>()
                    .tear_down()
            },
        },
    },
));
pub static SIMPLIFIED_LOWERING_FUZZ_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE)),
    Ptr::new(rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE, 1)),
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
    pub unsafe fn smi_constant_to_int_ptr_constant_p(&self, x: i32) {
        self.lower_graph(self.jsgraph().constant_no_hole(x as f64));
        let smi = bit_cast::<isize, _>(Ptr::to(&mut Smi::from_int(x)));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = is_int_ptr_constant(smi));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_return(t, t_3, t_4));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_2)
            );
            t_5.call(gtest_ar.p(), c"graph()->end()->InputAt(1)".p(), Ptr::to(&mut self.graph().end().input_at(1)));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-lowering-unittest.cc".p(),
                    91,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringTestSmiConstantToIntPtrConstantTest {
    pub base: SimplifiedLoweringTest,
}

rt::derives!(SimplifiedLoweringTestSmiConstantToIntPtrConstantTest, base: SimplifiedLoweringTest);

impl SimplifiedLoweringTestSmiConstantToIntPtrConstantTest {
    pub unsafe fn test_body(&self) {
        for x in rt::values_in(SMI_VALUES.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-lowering-unittest.cc".p(),
                        95,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    self.smi_constant_to_int_ptr_constant_p(x);
                    x_done = true;
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmiConstantToIntPtrConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_type_id_simplified_lowering_test(), SuiteApiResolver::<SimplifiedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-lowering-unittest.cc".p(), 94), SuiteApiResolver::<SimplifiedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-lowering-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedLoweringTestSmiConstantToIntPtrConstantTest>(TestFactoryImpl::<SimplifiedLoweringTestSmiConstantToIntPtrConstantTest>::new_simplified_lowering_test_smi_constant_to_int_ptr_constant_test())).0).release().cast())
    };
}

impl SimplifiedLoweringTestSmiConstantToIntPtrConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedLoweringTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_LOWERING_TEST_SMI_CONSTANT_TO_INT_PTR_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedLoweringTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SimplifiedLoweringTestSmiConstantToIntPtrConstantTestVtable {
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
        rt::temp!(t_6, Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_2>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_i32_registration_with_domains_base({
            *t.p().m() = string::with_value(c"SimplifiedLoweringFuzzTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_4.p().m() = string::with_value(c"SmiConstantToIntPtrConstantP".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_4.live();
            *t_5.p().m() = string::with_value(
                c"../../test/unittests/compiler/simplified-lowering-unittest.cc".p(),
                rt::zeroed!(allocator<i8>),
            );
            get_registration_with_fixture::<SimplifiedLoweringFuzzTest, DefaultRegistrationBase1<i32>>(
                t_2.p(),
                a,
                a_2,
                t_5.live(),
                98,
                rt::MemberFn::new(
                    SimplifiedLoweringTest::smi_constant_to_int_ptr_constant_p_plain
                        as unsafe fn(*mut SimplifiedLoweringTest, i32),
                ),
            );
            t_2.live().with_domains_move::<InRangeImpl<i32>, tuple_1_2, tuple_1_2, TupleInRangeImpl<InRangeImpl<i32>>>(
                t_6.p(),
                {
                    in_range(t_3.p(), Smi::MIN_VALUE, Smi::MAX_VALUE);
                    t_3.live()
                },
            );
            t_6.live()
        })
    };
}
