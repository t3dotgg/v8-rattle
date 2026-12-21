// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/common-operator-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::{
    UniquePtrCommonOperatorTestBeginRegionTest, UniquePtrCommonOperatorTestBranchTest,
    UniquePtrCommonOperatorTestDeoptimizeParametersTest, UniquePtrCommonOperatorTestEndTest,
    UniquePtrCommonOperatorTestFinishRegionTest, UniquePtrCommonOperatorTestFloat32ConstantTest,
    UniquePtrCommonOperatorTestFloat64ConstantTest, UniquePtrCommonOperatorTestFrameStateInfoTest,
    UniquePtrCommonOperatorTestIfValueTest, UniquePtrCommonOperatorTestNumberConstantTest,
    UniquePtrCommonOperatorTestProjectionTest, UniquePtrCommonOperatorTestReturnTest,
    UniquePtrCommonOperatorTestSelectTest, UniquePtrCommonOperatorTestSwitchTest, allocator, make_unique,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::tuple::{TupleImplUsize, TupleParamGenerator, make_tuple};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{BitEqualToF32, BitEqualToF64};
use crate::src::base::logging::check;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, DeoptimizeParameters, IfValueParameters, RegionObservability,
    branch_hint_of, eq_if_value_parameters, hash_value_deoptimize_parameters, if_value_parameters_of,
    projection_index_of, select_parameters_of,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{
    FrameStateInfo, FrameStateType, OutputFrameStateCombine, hash_value_frame_state_info,
};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpHash, OpHashF32, OpHashF64, OpShl, Operator, OperatorProperty,
    op_parameter,
};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle_2;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_deoptimize_parameters, cmp_helper_ne_frame_state_info,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_common_operator_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterfaceVtable, expect_eq, expect_eq_2, expect_ne_3, expect_ne_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{expect_pred2_2, expect_pred2_3};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// -----------------------------------------------------------------------------
// Shared operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOperator {
    pub constructor: rt::MemberFn,
    pub opcode: IrOpcodeValue,
    pub properties: Flags<OperatorProperty, u8>,
    pub value_input_count: i32,
    pub effect_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
    pub effect_output_count: i32,
    pub control_output_count: i32,
}

pub unsafe fn print_shared_operator(os: Ptr<ostream>, fop: Ptr<SharedOperator>) -> Ptr<ostream> {
    print_str(os, IrOpcode::mnemonic(fop.opcode))
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<SharedOperator>>: op_shl(os: Self, fop: Ptr<SharedOperator>) -> Self = print_shared_operator);

pub static SHARED_OPERATORS: rt::Const<[SharedOperator; 7]> = rt::Const::new([
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::dead_plain as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::Dead,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Foldable as u8, _of: PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 0,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_true_plain as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfTrue,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Kontrol as u8, _of: PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_false_plain as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfFalse,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Kontrol as u8, _of: PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_success_plain as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfSuccess,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Kontrol as u8, _of: PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_exception_plain as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfException,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Kontrol as u8, _of: PhantomData },
        value_input_count: 0,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::throw_plain as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::Throw,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Kontrol as u8, _of: PhantomData },
        value_input_count: 0,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::terminate_plain as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::Terminate,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Kontrol as u8, _of: PhantomData },
        value_input_count: 0,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest {
    pub base_with_zone_mixin: TestWithZone,
    pub base_with_param_interface: WithParamInterface<SharedOperator>,
}

rt::derives!(CommonSharedOperatorTest, base_with_zone_mixin: TestWithZone);

impl CommonSharedOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *rt::base_after!(self.p(), TestWithZone, WithParamInterface<SharedOperator>).m() =
            WithParamInterface::<SharedOperator>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TestWithZone, WithParamInterface<SharedOperator>).destroy();
        TestWithZone::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestVtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTest),
    pub delete: unsafe fn(*mut CommonSharedOperatorTest),
    pub set_up: unsafe fn(*mut CommonSharedOperatorTest),
    pub tear_down: unsafe fn(*mut CommonSharedOperatorTest),
    pub test_body: unsafe fn(*mut CommonSharedOperatorTest),
    pub setup: unsafe fn(*mut CommonSharedOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_SHARED_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTestVtable>,
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonSharedOperatorTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CommonSharedOperatorTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CommonSharedOperatorTest, base_with_param_interface))
                    .cast::<CommonSharedOperatorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CommonSharedOperatorTest, base_with_param_interface))
                    .cast::<CommonSharedOperatorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestInstancesAreGloballySharedTest {
    pub base: CommonSharedOperatorTest,
}

rt::derives!(CommonSharedOperatorTestInstancesAreGloballySharedTest, base: CommonSharedOperatorTest);

impl CommonSharedOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(&self) {
        let sop = WithParamInterface::<SharedOperator>::get_param();
        rt::local!(common1 = CommonOperatorBuilder::construct(self.zone()));
        rt::local!(common2 = CommonOperatorBuilder::construct(self.zone()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"(common1.*sop.constructor)()".p(), c"(common2.*sop.constructor)()".p(), Ptr::to(&mut Ptr::new(sop.constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common1)(sop.constructor.adjust(common1).raw()))), Ptr::to(&mut Ptr::new(sop.constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common2)(sop.constructor.adjust(common2).raw())))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                    72,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = CommonSharedOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl CommonSharedOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(&self) { CommonSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_common_shared_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"CommonSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        68,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"CommonSharedOperatorTest".p(),
                c"InstancesAreGloballyShared".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>())
                        .cast::<TestMetaFactory<Self, SharedOperator>>(),
                    TestMetaFactory::<Self, SharedOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        68,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        CommonSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestInstancesAreGloballySharedTestVtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTestInstancesAreGloballySharedTest),
    pub delete: unsafe fn(*mut CommonSharedOperatorTestInstancesAreGloballySharedTest),
    pub set_up: unsafe fn(*mut CommonSharedOperatorTestInstancesAreGloballySharedTest),
    pub tear_down: unsafe fn(*mut CommonSharedOperatorTestInstancesAreGloballySharedTest),
    pub test_body: unsafe fn(*mut CommonSharedOperatorTestInstancesAreGloballySharedTest),
    pub setup:
        unsafe fn(*mut CommonSharedOperatorTestInstancesAreGloballySharedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTestInstancesAreGloballySharedTestVtable>,
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonSharedOperatorTestInstancesAreGloballySharedTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTestInstancesAreGloballySharedTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        CommonSharedOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                    .cast::<CommonSharedOperatorTestInstancesAreGloballySharedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        CommonSharedOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                    .cast::<CommonSharedOperatorTestInstancesAreGloballySharedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            CommonSharedOperatorTestInstancesAreGloballySharedTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub base: CommonSharedOperatorTest,
}

rt::derives!(CommonSharedOperatorTestNumberOfInputsAndOutputsTest, base: CommonSharedOperatorTest);

impl CommonSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let sop = WithParamInterface::<SharedOperator>::get_param();
        let op = Ptr::new(sop.constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
            sop.constructor.adjust(common).raw(),
        ));
        expect_eq!(
            sop.value_input_count.p(),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"sop.value_input_count",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            81
        );
        expect_eq!(
            sop.effect_input_count.p(),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"sop.effect_input_count",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            82
        );
        expect_eq!(
            sop.control_input_count.p(),
            Ptr::to(&mut op.control_input_count()),
            i32,
            i32,
            c"sop.control_input_count",
            c"op->ControlInputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            83
        );
        expect_eq!(
            Ptr::to(
                &mut sop.value_input_count.wrapping_add(sop.effect_input_count).wrapping_add(sop.control_input_count)
            ),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"sop.value_input_count + sop.effect_input_count + sop.control_input_count",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            86
        );
        expect_eq!(
            sop.value_output_count.p(),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"sop.value_output_count",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            88
        );
        expect_eq!(
            sop.effect_output_count.p(),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"sop.effect_output_count",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            89
        );
        expect_eq_2!(
            sop.control_output_count.p(),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"sop.control_output_count",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            90
        );
    }
}

pub static COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_common_shared_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        CommonSharedOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl CommonSharedOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(&self) { CommonSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_common_shared_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"CommonSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        76,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"CommonSharedOperatorTest".p(),
                c"NumberOfInputsAndOutputs".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>())
                        .cast::<TestMetaFactory<Self, SharedOperator>>(),
                    TestMetaFactory::<Self, SharedOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        76,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        CommonSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestNumberOfInputsAndOutputsTestVtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub delete: unsafe fn(*mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub set_up: unsafe fn(*mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub tear_down: unsafe fn(*mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub test_body: unsafe fn(*mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub setup:
        unsafe fn(*mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTestNumberOfInputsAndOutputsTestVtable>,
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonSharedOperatorTestNumberOfInputsAndOutputsTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                    .cast::<CommonSharedOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                    .cast::<CommonSharedOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestOpcodeIsCorrectTest {
    pub base: CommonSharedOperatorTest,
}

rt::derives!(CommonSharedOperatorTestOpcodeIsCorrectTest, base: CommonSharedOperatorTest);

impl CommonSharedOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let sop = WithParamInterface::<SharedOperator>::get_param();
        let op = Ptr::new(sop.constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
            sop.constructor.adjust(common).raw(),
        ));
        expect_eq_2!(
            sop.opcode.p(),
            Ptr::to(&mut op.opcode()),
            IrOpcodeValue,
            u16,
            c"sop.opcode",
            c"op->opcode()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            98
        );
    }
}

pub static COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_common_shared_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        CommonSharedOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl CommonSharedOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(&self) { CommonSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_common_shared_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"CommonSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        94,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"CommonSharedOperatorTest".p(),
                c"OpcodeIsCorrect".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>())
                        .cast::<TestMetaFactory<Self, SharedOperator>>(),
                    TestMetaFactory::<Self, SharedOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        94,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        CommonSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestOpcodeIsCorrectTestVtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTestOpcodeIsCorrectTest),
    pub delete: unsafe fn(*mut CommonSharedOperatorTestOpcodeIsCorrectTest),
    pub set_up: unsafe fn(*mut CommonSharedOperatorTestOpcodeIsCorrectTest),
    pub tear_down: unsafe fn(*mut CommonSharedOperatorTestOpcodeIsCorrectTest),
    pub test_body: unsafe fn(*mut CommonSharedOperatorTestOpcodeIsCorrectTest),
    pub setup: unsafe fn(*mut CommonSharedOperatorTestOpcodeIsCorrectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTestOpcodeIsCorrectTestVtable>,
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonSharedOperatorTestOpcodeIsCorrectTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<CommonSharedOperatorTestOpcodeIsCorrectTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<CommonSharedOperatorTestOpcodeIsCorrectTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestPropertiesTest {
    pub base: CommonSharedOperatorTest,
}

rt::derives!(CommonSharedOperatorTestPropertiesTest, base: CommonSharedOperatorTest);

impl CommonSharedOperatorTestPropertiesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let sop = WithParamInterface::<SharedOperator>::get_param();
        let op = Ptr::new(sop.constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
            sop.constructor.adjust(common).raw(),
        ));
        expect_eq_2!(sop.properties.p(), Ptr::to(&mut op.properties()), Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>, c"sop.properties", c"op->properties()", c"../../test/unittests/compiler/common-operator-unittest.cc", 106);
    }
}

pub static COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_common_shared_operator_test_properties_test_gtest_registering_dummy() {
    *COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        CommonSharedOperatorTestPropertiesTest::add_to_registry();
}

impl CommonSharedOperatorTestPropertiesTest {
    #[inline]
    pub unsafe fn destroy(&self) { CommonSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_common_shared_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"CommonSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        102,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"CommonSharedOperatorTest".p(),
                c"Properties".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>())
                        .cast::<TestMetaFactory<Self, SharedOperator>>(),
                    TestMetaFactory::<Self, SharedOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        102,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        CommonSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestPropertiesTestVtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTestPropertiesTest),
    pub delete: unsafe fn(*mut CommonSharedOperatorTestPropertiesTest),
    pub set_up: unsafe fn(*mut CommonSharedOperatorTestPropertiesTest),
    pub tear_down: unsafe fn(*mut CommonSharedOperatorTestPropertiesTest),
    pub test_body: unsafe fn(*mut CommonSharedOperatorTestPropertiesTest),
    pub setup: unsafe fn(*mut CommonSharedOperatorTestPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTestPropertiesTestVtable>,
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonSharedOperatorTestPropertiesTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                    .cast::<CommonSharedOperatorTestPropertiesTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                    .cast::<CommonSharedOperatorTestPropertiesTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_common_operator_test_common_shared_operator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<SharedOperator>,
) {
    gtest_common_operator_test_common_shared_operator_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_common_operator_test_common_shared_operator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<SharedOperator>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<SharedOperator>>>);
        {
            rt::temp!(t_2, ParamGenerator<SharedOperator>);
            values_in::<SharedOperator, 7>(t_2.p(), SHARED_OPERATORS.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_common_operator_test_common_shared_operator_test_eval_generator_plain(
    p0: *mut ParamGenerator<SharedOperator>,
) {
    gtest_common_operator_test_common_shared_operator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_common_operator_test_common_shared_operator_test_eval_generator_(
    ret: Ptr<ParamGenerator<SharedOperator>>,
) {
    values_in::<_, 7>(ret, SHARED_OPERATORS.p());
}

pub static GTEST_COMMON_OPERATOR_TEST_COMMON_SHARED_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_common_operator_test_common_shared_operator_test_dummy() {
    *GTEST_COMMON_OPERATOR_TEST_COMMON_SHARED_OPERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_common_shared_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"CommonSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        110,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_common_operator_test_common_shared_operator_test_eval_generator_plain),
                Some(gtest_common_operator_test_common_shared_operator_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                110,
            )
    };
}

// -----------------------------------------------------------------------------
// Other operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest {
    pub base: TestWithZone,
    pub common: CommonOperatorBuilder,
}

rt::derives!(CommonOperatorTest, base: TestWithZone);

impl CommonOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_VTABLE));
        self.common.construct(self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest),
    pub delete: unsafe fn(*mut CommonOperatorTest),
    pub set_up: unsafe fn(*mut CommonOperatorTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTest),
    pub test_body: unsafe fn(*mut CommonOperatorTest),
    pub setup: unsafe fn(*mut CommonOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorTestVtable {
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

pub static ARGUMENTS: rt::Const<[i32; 7]> = rt::Const::new([1, 5, 6, 42, 100, 10000, 65000]);

pub static CASES: rt::Const<[usize; 6]> = rt::Const::new([3, 4, 100, 255, 1024, 65000]);

pub static FLOAT_VALUES: rt::Const<[f32; 10]> = rt::Const::new([
    f32::NEG_INFINITY,
    f32::MIN_POSITIVE,
    -1.0,
    -0.0,
    0.0,
    1.0,
    f32::MAX,
    f32::INFINITY,
    f32::NAN,
    f32::from_bits(0x7FA00000),
]);

pub static INPUT_COUNTS: rt::Const<[usize; 6]> = rt::Const::new([3, 4, 100, 255, 1024, 65000]);

pub static INT32_VALUES: rt::Const<[i32; 100]> = rt::Const::new([
    i32::MIN,
    -1914954528,
    -1698749618,
    -1578693386,
    -1577976073,
    -1573998034,
    -1529085059,
    -1499540537,
    -1299205097,
    -1090814845,
    -938186388,
    -806828902,
    -750927650,
    -520676892,
    -513661538,
    -453036354,
    -433622833,
    -282638793,
    -28375,
    -27788,
    -22770,
    -18806,
    -14173,
    -11956,
    -11200,
    -10212,
    -8160,
    -3751,
    -2758,
    -1522,
    -121,
    -120,
    -118,
    -117,
    -106,
    -84,
    -80,
    -74,
    -59,
    -52,
    -48,
    -39,
    -35,
    -17,
    -11,
    -10,
    -9,
    -7,
    -5,
    0,
    9,
    12,
    17,
    23,
    29,
    31,
    33,
    35,
    40,
    47,
    55,
    56,
    62,
    64,
    67,
    68,
    69,
    74,
    79,
    84,
    89,
    90,
    97,
    104,
    118,
    124,
    126,
    127,
    7278,
    17787,
    24136,
    24202,
    25570,
    26680,
    30242,
    32399,
    420886487,
    642166225,
    821912648,
    822577803,
    851385718,
    1212241078,
    1411419304,
    1589626102,
    1596437184,
    1876245816,
    1954730266,
    2008792749,
    2045320228,
    i32::MAX,
]);

pub static BRANCH_HINTS: rt::Const<[BranchHint; 3]> =
    rt::Const::new([BranchHint::None, BranchHint::True, BranchHint::False]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestEndTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestEndTest, base: CommonOperatorTest);

impl CommonOperatorTestEndTest {
    pub unsafe fn test_body(&self) {
        for input_count in rt::values_in(INPUT_COUNTS.p()) {
            let mut input_count_done = false;
            while !input_count_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        172,
                        t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(input_count),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !input_count_done {
                    {
                        let op = self.common().end(input_count);
                        expect_eq!(
                            Ptr::to(&mut IrOpcodeValue::End),
                            Ptr::to(&mut op.opcode()),
                            IrOpcodeValue,
                            u16,
                            c"IrOpcode::kEnd",
                            c"op->opcode()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            174
                        );
                        expect_eq!(Ptr::to(&mut OperatorProperty::Kontrol), Ptr::to(&mut op.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kKontrol", c"op->properties()", c"../../test/unittests/compiler/common-operator-unittest.cc", 175);
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_input_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            176
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_input_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            177
                        );
                        expect_eq!(
                            input_count.p(),
                            Ptr::to(&mut (op.control_input_count() as u32)),
                            usize,
                            u32,
                            c"input_count",
                            c"static_cast<uint32_t>(op->ControlInputCount())",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            178
                        );
                        expect_eq!(
                            input_count.p(),
                            Ptr::to(&mut (OperatorProperties::get_total_input_count(op) as u32)),
                            usize,
                            u32,
                            c"input_count",
                            c"static_cast<uint32_t>( OperatorProperties::GetTotalInputCount(op))",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            180
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            181
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            182
                        );
                        expect_eq_2!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.control_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ControlOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            183
                        );
                    }
                    input_count_done = true;
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"End".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    171,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                171,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                171,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestEndTest>(
                    TestFactoryImpl::<CommonOperatorTestEndTest>::new_common_operator_test_end_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestEndTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestEndTest),
    pub delete: unsafe fn(*mut CommonOperatorTestEndTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestEndTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestEndTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestEndTest),
    pub setup: unsafe fn(*mut CommonOperatorTestEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_END_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorTestEndTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorTestEndTestVtable {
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
pub struct CommonOperatorTestReturnTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestReturnTest, base: CommonOperatorTest);

impl CommonOperatorTestReturnTest {
    pub unsafe fn test_body(&self) {
        for input_count in rt::values_in(ARGUMENTS.p()) {
            let mut input_count_done = false;
            while !input_count_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        189,
                        t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(input_count),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !input_count_done {
                    {
                        let op = self.common().return_(input_count);
                        expect_eq!(
                            Ptr::to(&mut IrOpcodeValue::Return),
                            Ptr::to(&mut op.opcode()),
                            IrOpcodeValue,
                            u16,
                            c"IrOpcode::kReturn",
                            c"op->opcode()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            191
                        );
                        expect_eq!(Ptr::to(&mut OperatorProperty::NoThrow), Ptr::to(&mut op.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kNoThrow", c"op->properties()", c"../../test/unittests/compiler/common-operator-unittest.cc", 192);
                        expect_eq!(
                            Ptr::to(&mut input_count.wrapping_add(1)),
                            Ptr::to(&mut op.value_input_count()),
                            i32,
                            i32,
                            c"input_count + 1",
                            c"op->ValueInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            193
                        );
                        expect_eq!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.effect_input_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->EffectInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            194
                        );
                        expect_eq!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.control_input_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ControlInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            195
                        );
                        expect_eq!(
                            Ptr::to(&mut 3i32.wrapping_add(input_count)),
                            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                            i32,
                            i32,
                            c"3 + input_count",
                            c"OperatorProperties::GetTotalInputCount(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            196
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            197
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            198
                        );
                        expect_eq_2!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.control_output_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ControlOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            199
                        );
                    }
                    input_count_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_return_test_test_info() {
    *COMMON_OPERATOR_TEST_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Return".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    188,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                188,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                188,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestReturnTest>(
                    TestFactoryImpl::<CommonOperatorTestReturnTest>::new_common_operator_test_return_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestReturnTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestReturnTest),
    pub delete: unsafe fn(*mut CommonOperatorTestReturnTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestReturnTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestReturnTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestReturnTest),
    pub setup: unsafe fn(*mut CommonOperatorTestReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorTestReturnTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorTestReturnTestVtable {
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
pub struct CommonOperatorTestBranchTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestBranchTest, base: CommonOperatorTest);

impl CommonOperatorTestBranchTest {
    pub unsafe fn test_body(&self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        205,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let op = self.common().branch(hint, BranchSemantics::Unspecified);
                        expect_eq!(
                            Ptr::to(&mut IrOpcodeValue::Branch),
                            Ptr::to(&mut op.opcode()),
                            IrOpcodeValue,
                            u16,
                            c"IrOpcode::kBranch",
                            c"op->opcode()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            207
                        );
                        expect_eq!(Ptr::to(&mut OperatorProperty::Kontrol), Ptr::to(&mut op.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kKontrol", c"op->properties()", c"../../test/unittests/compiler/common-operator-unittest.cc", 208);
                        expect_eq!(
                            hint.p(),
                            Ptr::to(&mut branch_hint_of(op)),
                            BranchHint,
                            BranchHint,
                            c"hint",
                            c"BranchHintOf(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            209
                        );
                        expect_eq!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.value_input_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ValueInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            210
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_input_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            211
                        );
                        expect_eq!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.control_input_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ControlInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            212
                        );
                        expect_eq!(
                            Ptr::to(&mut 2),
                            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                            i32,
                            i32,
                            c"2",
                            c"OperatorProperties::GetTotalInputCount(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            213
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            214
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            215
                        );
                        expect_eq_2!(
                            Ptr::to(&mut 2),
                            Ptr::to(&mut op.control_output_count()),
                            i32,
                            i32,
                            c"2",
                            c"op->ControlOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            216
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_BRANCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_branch_test_test_info() {
    *COMMON_OPERATOR_TEST_BRANCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Branch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    204,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                204,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                204,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestBranchTest>(
                    TestFactoryImpl::<CommonOperatorTestBranchTest>::new_common_operator_test_branch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestBranchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_BRANCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestBranchTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestBranchTest),
    pub delete: unsafe fn(*mut CommonOperatorTestBranchTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestBranchTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestBranchTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestBranchTest),
    pub setup: unsafe fn(*mut CommonOperatorTestBranchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_BRANCH_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorTestBranchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorTestBranchTestVtable {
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
pub struct CommonOperatorTestSwitchTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestSwitchTest, base: CommonOperatorTest);

impl CommonOperatorTestSwitchTest {
    pub unsafe fn test_body(&self) {
        for cases in rt::values_in(CASES.p()) {
            let mut cases_done = false;
            while !cases_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        222,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"cases\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(cases),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !cases_done {
                    {
                        let op = self.common().switch(cases);
                        expect_eq!(
                            Ptr::to(&mut IrOpcodeValue::Switch),
                            Ptr::to(&mut op.opcode()),
                            IrOpcodeValue,
                            u16,
                            c"IrOpcode::kSwitch",
                            c"op->opcode()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            224
                        );
                        expect_eq!(Ptr::to(&mut OperatorProperty::Kontrol), Ptr::to(&mut op.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kKontrol", c"op->properties()", c"../../test/unittests/compiler/common-operator-unittest.cc", 225);
                        expect_eq!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.value_input_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ValueInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            226
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_input_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            227
                        );
                        expect_eq!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.control_input_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ControlInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            228
                        );
                        expect_eq!(
                            Ptr::to(&mut 2),
                            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                            i32,
                            i32,
                            c"2",
                            c"OperatorProperties::GetTotalInputCount(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            229
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            230
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            231
                        );
                        expect_eq_2!(
                            Ptr::to(&mut (cases as i32)),
                            Ptr::to(&mut op.control_output_count()),
                            i32,
                            i32,
                            c"static_cast<int>(cases)",
                            c"op->ControlOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            232
                        );
                    }
                    cases_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_switch_test_test_info() {
    *COMMON_OPERATOR_TEST_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Switch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    221,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                221,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                221,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestSwitchTest>(
                    TestFactoryImpl::<CommonOperatorTestSwitchTest>::new_common_operator_test_switch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestSwitchTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestSwitchTest),
    pub delete: unsafe fn(*mut CommonOperatorTestSwitchTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestSwitchTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestSwitchTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestSwitchTest),
    pub setup: unsafe fn(*mut CommonOperatorTestSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_SWITCH_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorTestSwitchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorTestSwitchTestVtable {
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
pub struct CommonOperatorTestIfValueTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestIfValueTest, base: CommonOperatorTest);

impl CommonOperatorTestIfValueTest {
    pub unsafe fn test_body(&self) {
        for value in rt::values_in(INT32_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        238,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"value\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(value),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !value_done {
                    for order in rt::values_in(INT32_VALUES.p()) {
                        let mut order_done = false;
                        while !order_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                    239,
                                    t.shl_i8_array::<6>(Ptr::new(rt::literal(b"order\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(order),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !order_done {
                                {
                                    let op = self.common().if_value(value, order, BranchHint::None);
                                    expect_eq!(
                                        Ptr::to(&mut IrOpcodeValue::IfValue),
                                        Ptr::to(&mut op.opcode()),
                                        IrOpcodeValue,
                                        u16,
                                        c"IrOpcode::kIfValue",
                                        c"op->opcode()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        241
                                    );
                                    expect_eq!(Ptr::to(&mut OperatorProperty::Kontrol), Ptr::to(&mut op.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kKontrol", c"op->properties()", c"../../test/unittests/compiler/common-operator-unittest.cc", 242);
                                    {
                                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_5::<IfValueParameters>(c"IfValueParameters(value, order)".p(), c"IfValueParametersOf(op)".p(), Ptr::to(&mut IfValueParameters::new(value, order, BranchHint::None)), if_value_parameters_of(op)));
                                        if !gtest_ar.to_bool() {
                                            rt::object!(t = Message::construct());
                                            rt::object!(
                                                t_2 = AssertHelper::construct(
                                                    TestPartResultType::NonFatalFailure,
                                                    c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                                    243,
                                                    gtest_ar.failure_message()
                                                )
                                            );
                                            t_2.assign(t);
                                        }
                                    }
                                    expect_eq!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.value_input_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->ValueInputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        244
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.effect_input_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->EffectInputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        245
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 1),
                                        Ptr::to(&mut op.control_input_count()),
                                        i32,
                                        i32,
                                        c"1",
                                        c"op->ControlInputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        246
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 1),
                                        Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                                        i32,
                                        i32,
                                        c"1",
                                        c"OperatorProperties::GetTotalInputCount(op)",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        247
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.value_output_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->ValueOutputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        248
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.effect_output_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->EffectOutputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        249
                                    );
                                    expect_eq_2!(
                                        Ptr::to(&mut 1),
                                        Ptr::to(&mut op.control_output_count()),
                                        i32,
                                        i32,
                                        c"1",
                                        c"op->ControlOutputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        250
                                    );
                                }
                                order_done = true;
                            }
                        }
                    }
                    value_done = true;
                }
            }
        }
        // Specific test for a regression in the IfValueParameters operator==.
        check!(
            !eq_if_value_parameters(
                Ptr::to(&mut IfValueParameters::new(0, 0, BranchHint::None)),
                Ptr::to(&mut IfValueParameters::new(1, 0, BranchHint::None))
            ),
            c"!(IfValueParameters(0, 0) == IfValueParameters(1, 0))"
        );
        check!(
            !eq_if_value_parameters(
                Ptr::to(&mut IfValueParameters::new(0, 0, BranchHint::None)),
                Ptr::to(&mut IfValueParameters::new(0, 1, BranchHint::None))
            ),
            c"!(IfValueParameters(0, 0) == IfValueParameters(0, 1))"
        );
        check!(
            !eq_if_value_parameters(
                Ptr::to(&mut IfValueParameters::new(0, 1, BranchHint::False)),
                Ptr::to(&mut IfValueParameters::new(0, 1, BranchHint::True))
            ),
            c"!(IfValueParameters(0, 1, BranchHint::kFalse) == IfValueParameters(0, 1, BranchHint::kTrue))"
        );
    }
}

pub static COMMON_OPERATOR_TEST_IF_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_if_value_test_test_info() {
    *COMMON_OPERATOR_TEST_IF_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IfValue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    237,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                237,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                237,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestIfValueTest>(
                    TestFactoryImpl::<CommonOperatorTestIfValueTest>::new_common_operator_test_if_value_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestIfValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_IF_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestIfValueTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestIfValueTest),
    pub delete: unsafe fn(*mut CommonOperatorTestIfValueTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestIfValueTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestIfValueTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestIfValueTest),
    pub setup: unsafe fn(*mut CommonOperatorTestIfValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_IF_VALUE_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorTestIfValueTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorTestIfValueTestVtable {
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
pub struct CommonOperatorTestSelectTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestSelectTest, base: CommonOperatorTest);

impl CommonOperatorTestSelectTest {
    pub unsafe fn test_body(&self) {
        for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
            let mut rep_done = false;
            while !rep_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        270,
                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"rep\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(rep),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !rep_done {
                    for hint in rt::values_in(BRANCH_HINTS.p()) {
                        let mut hint_done = false;
                        while !hint_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                    271,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(hint),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !hint_done {
                                {
                                    let op = self.common().select(rep, hint, BranchSemantics::Unspecified);
                                    expect_eq!(
                                        Ptr::to(&mut IrOpcodeValue::Select),
                                        Ptr::to(&mut op.opcode()),
                                        IrOpcodeValue,
                                        u16,
                                        c"IrOpcode::kSelect",
                                        c"op->opcode()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        273
                                    );
                                    expect_eq!(Ptr::to(&mut OperatorProperty::Pure), Ptr::to(&mut op.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kPure", c"op->properties()", c"../../test/unittests/compiler/common-operator-unittest.cc", 274);
                                    expect_eq!(
                                        rep.p(),
                                        Ptr::to(&mut select_parameters_of(op).representation()),
                                        MachineRepresentation,
                                        MachineRepresentation,
                                        c"rep",
                                        c"SelectParametersOf(op).representation()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        275
                                    );
                                    expect_eq!(
                                        hint.p(),
                                        Ptr::to(&mut select_parameters_of(op).hint()),
                                        BranchHint,
                                        BranchHint,
                                        c"hint",
                                        c"SelectParametersOf(op).hint()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        276
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 3),
                                        Ptr::to(&mut op.value_input_count()),
                                        i32,
                                        i32,
                                        c"3",
                                        c"op->ValueInputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        277
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.effect_input_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->EffectInputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        278
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.control_input_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->ControlInputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        279
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 3),
                                        Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                                        i32,
                                        i32,
                                        c"3",
                                        c"OperatorProperties::GetTotalInputCount(op)",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        280
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 1),
                                        Ptr::to(&mut op.value_output_count()),
                                        i32,
                                        i32,
                                        c"1",
                                        c"op->ValueOutputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        281
                                    );
                                    expect_eq!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.effect_output_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->EffectOutputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        282
                                    );
                                    expect_eq_2!(
                                        Ptr::to(&mut 0),
                                        Ptr::to(&mut op.control_output_count()),
                                        i32,
                                        i32,
                                        c"0",
                                        c"op->ControlOutputCount()",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        283
                                    );
                                }
                                hint_done = true;
                            }
                        }
                    }
                    rep_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_SELECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_select_test_test_info() {
    *COMMON_OPERATOR_TEST_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Select".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    262,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                262,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                262,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestSelectTest>(
                    TestFactoryImpl::<CommonOperatorTestSelectTest>::new_common_operator_test_select_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static MACHINE_REPRESENTATIONS: rt::Const<[MachineRepresentation; 8]> = rt::Const::new([
    MachineRepresentation::Bit,
    MachineRepresentation::Word8,
    MachineRepresentation::Word16,
    MachineRepresentation::Word32,
    MachineRepresentation::Word64,
    MachineRepresentation::Float32,
    MachineRepresentation::Float64,
    MachineRepresentation::Tagged,
]);

impl CommonOperatorTestSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestSelectTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestSelectTest),
    pub delete: unsafe fn(*mut CommonOperatorTestSelectTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestSelectTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestSelectTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestSelectTest),
    pub setup: unsafe fn(*mut CommonOperatorTestSelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_SELECT_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorTestSelectTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorTestSelectTestVtable {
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
pub struct CommonOperatorTestFloat32ConstantTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestFloat32ConstantTest, base: CommonOperatorTest);

impl CommonOperatorTestFloat32ConstantTest {
    pub unsafe fn test_body(&self) {
        for value in rt::values_in(FLOAT_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        290,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"value\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(value),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !value_done {
                    {
                        let op = self.common().float32_constant(value);
                        expect_pred2_3!(
                            rt::zeroed!(BitEqualToF32),
                            value.p(),
                            op_parameter::<f32, OpEqualToF32, OpHashF32>(op),
                            c"base::bit_equal_to<float>()",
                            c"value",
                            c"OpParameter<float>(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            292
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_input_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            293
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                            i32,
                            i32,
                            c"0",
                            c"OperatorProperties::GetTotalInputCount(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            294
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.control_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ControlOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            295
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            296
                        );
                        expect_eq_2!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.value_output_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ValueOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            297
                        );
                    }
                    value_done = true;
                }
            }
        }
        for v1 in rt::values_in(FLOAT_VALUES.p()) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        299,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(FLOAT_VALUES.p()) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                    300,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                {
                                    let op1 = self.common().float32_constant(v1);
                                    let op2 = self.common().float32_constant(v2);
                                    expect_eq_2!(
                                        Ptr::to(&mut (bit_cast::<u32, _>(v1.p()) == bit_cast::<u32, _>(v2.p()))),
                                        Ptr::to(&mut op1.dyn_equals(op2)),
                                        bool,
                                        bool,
                                        c"base::bit_cast<uint32_t>(v1) == base::bit_cast<uint32_t>(v2)",
                                        c"op1->Equals(op2)",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        304
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_FLOAT32_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_float32_constant_test_test_info() {
    *COMMON_OPERATOR_TEST_FLOAT32_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32Constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_type_id_common_operator_test(), SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 289), SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestFloat32ConstantTest>(TestFactoryImpl::<CommonOperatorTestFloat32ConstantTest>::new_common_operator_test_float32_constant_test())).0).release().cast())
    };
}

impl CommonOperatorTestFloat32ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_TEST_FLOAT32_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFloat32ConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestFloat32ConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorTestFloat32ConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestFloat32ConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestFloat32ConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestFloat32ConstantTest),
    pub setup: unsafe fn(*mut CommonOperatorTestFloat32ConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_FLOAT32_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestFloat32ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestFloat32ConstantTestVtable {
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
pub struct CommonOperatorTestFloat64ConstantTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestFloat64ConstantTest, base: CommonOperatorTest);

impl CommonOperatorTestFloat64ConstantTest {
    pub unsafe fn test_body(&self) {
        for at_1 in rt::each_in(FLOAT_VALUES.p()) {
            let value = *at_1 as f64;
            let mut value_done = false;
            while !value_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        311,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"value\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(value),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !value_done {
                    {
                        let op = self.common().float64_constant(value);
                        expect_pred2_2!(
                            rt::zeroed!(BitEqualToF64),
                            value.p(),
                            Ptr::to(&mut op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(op).get_scalar()),
                            c"base::bit_equal_to<double>()",
                            c"value",
                            c"OpParameter<Float64>(op).get_scalar()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            314
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_input_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            315
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                            i32,
                            i32,
                            c"0",
                            c"OperatorProperties::GetTotalInputCount(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            316
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.control_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ControlOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            317
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            318
                        );
                        expect_eq_2!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.value_output_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ValueOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            319
                        );
                    }
                    value_done = true;
                }
            }
        }
        for at_2 in rt::each_in(FLOAT_VALUES.p()) {
            let v1 = *at_2 as f64;
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        321,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for at_3 in rt::each_in(FLOAT_VALUES.p()) {
                        let v2 = *at_3 as f64;
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                    322,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                {
                                    let op1 = self.common().float64_constant(v1);
                                    let op2 = self.common().float64_constant(v2);
                                    expect_eq_2!(
                                        Ptr::to(&mut (bit_cast::<usize, _>(v1.p()) == bit_cast::<usize, _>(v2.p()))),
                                        Ptr::to(&mut op1.dyn_equals(op2)),
                                        bool,
                                        bool,
                                        c"base::bit_cast<uint64_t>(v1) == base::bit_cast<uint64_t>(v2)",
                                        c"op1->Equals(op2)",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        326
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_FLOAT64_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_float64_constant_test_test_info() {
    *COMMON_OPERATOR_TEST_FLOAT64_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64Constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 310)).0), get_type_id_common_operator_test(), SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 310), SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 310), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestFloat64ConstantTest>(TestFactoryImpl::<CommonOperatorTestFloat64ConstantTest>::new_common_operator_test_float64_constant_test())).0).release().cast())
    };
}

impl CommonOperatorTestFloat64ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_TEST_FLOAT64_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFloat64ConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestFloat64ConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorTestFloat64ConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestFloat64ConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestFloat64ConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestFloat64ConstantTest),
    pub setup: unsafe fn(*mut CommonOperatorTestFloat64ConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_FLOAT64_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestFloat64ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestFloat64ConstantTestVtable {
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
pub struct CommonOperatorTestNumberConstantTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestNumberConstantTest, base: CommonOperatorTest);

impl CommonOperatorTestNumberConstantTest {
    pub unsafe fn test_body(&self) {
        for at_1 in rt::each_in(FLOAT_VALUES.p()) {
            let value = *at_1 as f64;
            let mut value_done = false;
            while !value_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        333,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"value\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(value),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !value_done {
                    {
                        let op = self.common().number_constant(value);
                        expect_pred2_2!(
                            rt::zeroed!(BitEqualToF64),
                            value.p(),
                            op_parameter::<f64, OpEqualToF64, OpHashF64>(op),
                            c"base::bit_equal_to<double>()",
                            c"value",
                            c"OpParameter<double>(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            335
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.value_input_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ValueInputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            336
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                            i32,
                            i32,
                            c"0",
                            c"OperatorProperties::GetTotalInputCount(op)",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            337
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.control_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->ControlOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            338
                        );
                        expect_eq!(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut op.effect_output_count()),
                            i32,
                            i32,
                            c"0",
                            c"op->EffectOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            339
                        );
                        expect_eq_2!(
                            Ptr::to(&mut 1),
                            Ptr::to(&mut op.value_output_count()),
                            i32,
                            i32,
                            c"1",
                            c"op->ValueOutputCount()",
                            c"../../test/unittests/compiler/common-operator-unittest.cc",
                            340
                        );
                    }
                    value_done = true;
                }
            }
        }
        for at_2 in rt::each_in(FLOAT_VALUES.p()) {
            let v1 = *at_2 as f64;
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        342,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for at_3 in rt::each_in(FLOAT_VALUES.p()) {
                        let v2 = *at_3 as f64;
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                                    343,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                {
                                    let op1 = self.common().number_constant(v1);
                                    let op2 = self.common().number_constant(v2);
                                    expect_eq_2!(
                                        Ptr::to(&mut (bit_cast::<usize, _>(v1.p()) == bit_cast::<usize, _>(v2.p()))),
                                        Ptr::to(&mut op1.dyn_equals(op2)),
                                        bool,
                                        bool,
                                        c"base::bit_cast<uint64_t>(v1) == base::bit_cast<uint64_t>(v2)",
                                        c"op1->Equals(op2)",
                                        c"../../test/unittests/compiler/common-operator-unittest.cc",
                                        347
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_number_constant_test_test_info() {
    *COMMON_OPERATOR_TEST_NUMBER_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 332)).0), get_type_id_common_operator_test(), SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 332), SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 332), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestNumberConstantTest>(TestFactoryImpl::<CommonOperatorTestNumberConstantTest>::new_common_operator_test_number_constant_test())).0).release().cast())
    };
}

impl CommonOperatorTestNumberConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_NUMBER_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestNumberConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestNumberConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorTestNumberConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestNumberConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestNumberConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestNumberConstantTest),
    pub setup: unsafe fn(*mut CommonOperatorTestNumberConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_NUMBER_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestNumberConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestNumberConstantTestVtable {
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
pub struct CommonOperatorTestBeginRegionTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestBeginRegionTest, base: CommonOperatorTest);

impl CommonOperatorTestBeginRegionTest {
    pub unsafe fn test_body(&self) {
        {
            let op = self.common().begin_region(RegionObservability::Observable);
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut op.effect_input_count()),
                i32,
                i32,
                c"1",
                c"op->EffectInputCount()",
                c"../../test/unittests/compiler/common-operator-unittest.cc",
                357
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                i32,
                i32,
                c"1",
                c"OperatorProperties::GetTotalInputCount(op)",
                c"../../test/unittests/compiler/common-operator-unittest.cc",
                358
            );
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut op.control_output_count()),
                i32,
                i32,
                c"0",
                c"op->ControlOutputCount()",
                c"../../test/unittests/compiler/common-operator-unittest.cc",
                359
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut op.effect_output_count()),
                i32,
                i32,
                c"1",
                c"op->EffectOutputCount()",
                c"../../test/unittests/compiler/common-operator-unittest.cc",
                360
            );
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut op.value_output_count()),
                i32,
                i32,
                c"0",
                c"op->ValueOutputCount()",
                c"../../test/unittests/compiler/common-operator-unittest.cc",
                361
            );
        }
        let op = self.common().begin_region(RegionObservability::NotObservable);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"1",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            366
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"1",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            367
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"0",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            368
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"1",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            369
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"0",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            370
        );
    }
}

pub static COMMON_OPERATOR_TEST_BEGIN_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_begin_region_test_test_info() {
    *COMMON_OPERATOR_TEST_BEGIN_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BeginRegion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    353,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                353,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                353,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestBeginRegionTest>(
                    TestFactoryImpl::<CommonOperatorTestBeginRegionTest>::new_common_operator_test_begin_region_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestBeginRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_BEGIN_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestBeginRegionTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestBeginRegionTest),
    pub delete: unsafe fn(*mut CommonOperatorTestBeginRegionTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestBeginRegionTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestBeginRegionTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestBeginRegionTest),
    pub setup: unsafe fn(*mut CommonOperatorTestBeginRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_BEGIN_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestBeginRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestBeginRegionTestVtable {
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
pub struct CommonOperatorTestFinishRegionTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestFinishRegionTest, base: CommonOperatorTest);

impl CommonOperatorTestFinishRegionTest {
    pub unsafe fn test_body(&self) {
        let op = self.common().finish_region();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"1",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            376
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"1",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            377
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"2",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            378
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"0",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            379
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"1",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            380
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"1",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            381
        );
    }
}

pub static COMMON_OPERATOR_TEST_FINISH_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_finish_region_test_test_info() {
    *COMMON_OPERATOR_TEST_FINISH_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FinishRegion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    374,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                374,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                374,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestFinishRegionTest>(
                    TestFactoryImpl::<CommonOperatorTestFinishRegionTest>::new_common_operator_test_finish_region_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestFinishRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_FINISH_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFinishRegionTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestFinishRegionTest),
    pub delete: unsafe fn(*mut CommonOperatorTestFinishRegionTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestFinishRegionTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestFinishRegionTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestFinishRegionTest),
    pub setup: unsafe fn(*mut CommonOperatorTestFinishRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_FINISH_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestFinishRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestFinishRegionTestVtable {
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
pub struct CommonOperatorTestProjectionTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestProjectionTest, base: CommonOperatorTest);

impl CommonOperatorTestProjectionTest {
    pub unsafe fn test_body(&self) {
        let mut index_i: usize = 0;
        while index_i <= 3 {
            let mut index_done = false;
            while !index_done {
                let index = index_i;
                while !index_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            385,
                            t.shl_i8_array::<6>(Ptr::new(rt::literal(b"index\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(index),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !index_done {
                        {
                            let op = self.common().projection(index);
                            expect_eq!(
                                index.p(),
                                Ptr::to(&mut projection_index_of(op)),
                                usize,
                                usize,
                                c"index",
                                c"ProjectionIndexOf(op)",
                                c"../../test/unittests/compiler/common-operator-unittest.cc",
                                387
                            );
                            expect_eq!(
                                Ptr::to(&mut 1),
                                Ptr::to(&mut op.value_input_count()),
                                i32,
                                i32,
                                c"1",
                                c"op->ValueInputCount()",
                                c"../../test/unittests/compiler/common-operator-unittest.cc",
                                388
                            );
                            expect_eq!(
                                Ptr::to(&mut 1),
                                Ptr::to(&mut op.control_input_count()),
                                i32,
                                i32,
                                c"1",
                                c"op->ControlInputCount()",
                                c"../../test/unittests/compiler/common-operator-unittest.cc",
                                389
                            );
                            expect_eq!(
                                Ptr::to(&mut 2),
                                Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
                                i32,
                                i32,
                                c"2",
                                c"OperatorProperties::GetTotalInputCount(op)",
                                c"../../test/unittests/compiler/common-operator-unittest.cc",
                                390
                            );
                            expect_eq!(
                                Ptr::to(&mut 0),
                                Ptr::to(&mut op.control_output_count()),
                                i32,
                                i32,
                                c"0",
                                c"op->ControlOutputCount()",
                                c"../../test/unittests/compiler/common-operator-unittest.cc",
                                391
                            );
                            expect_eq!(
                                Ptr::to(&mut 0),
                                Ptr::to(&mut op.effect_output_count()),
                                i32,
                                i32,
                                c"0",
                                c"op->EffectOutputCount()",
                                c"../../test/unittests/compiler/common-operator-unittest.cc",
                                392
                            );
                            expect_eq_2!(
                                Ptr::to(&mut 1),
                                Ptr::to(&mut op.value_output_count()),
                                i32,
                                i32,
                                c"1",
                                c"op->ValueOutputCount()",
                                c"../../test/unittests/compiler/common-operator-unittest.cc",
                                393
                            );
                        }
                        index_done = true;
                    }
                }
            }
            index_i += 1;
        }
    }
}

pub static COMMON_OPERATOR_TEST_PROJECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_projection_test_test_info() {
    *COMMON_OPERATOR_TEST_PROJECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Projection".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    384,
                ))
                .0,
            ),
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                384,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                384,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestProjectionTest>(
                    TestFactoryImpl::<CommonOperatorTestProjectionTest>::new_common_operator_test_projection_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CommonOperatorTestProjectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_TEST_PROJECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestProjectionTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestProjectionTest),
    pub delete: unsafe fn(*mut CommonOperatorTestProjectionTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestProjectionTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestProjectionTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestProjectionTest),
    pub setup: unsafe fn(*mut CommonOperatorTestProjectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_PROJECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestProjectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestProjectionTestVtable {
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
pub struct CommonOperatorTestDeoptimizeParametersTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestDeoptimizeParametersTest, base: CommonOperatorTest);

impl CommonOperatorTestDeoptimizeParametersTest {
    pub unsafe fn test_body(&self) {
        let feedback1 = FeedbackSource::new();
        rt::local!(feedback2 = FeedbackSource::construct(Handle_2::new(), FeedbackSlot::with_id(0)));
        let p1 = DeoptimizeParameters::new(DeoptimizeReason::NotASmi, feedback1);
        let p2 = DeoptimizeParameters::new(DeoptimizeReason::NotASmi, feedback1);
        let p3 = DeoptimizeParameters::new(DeoptimizeReason::WrongMap, feedback1);
        let p4 = DeoptimizeParameters::new(DeoptimizeReason::NotASmi, *feedback2);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_7::<DeoptimizeParameters>(c"p1".p(), c"p2".p(), p1.p(), p2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        404,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut hash_value_deoptimize_parameters(p1)),
            Ptr::to(&mut hash_value_deoptimize_parameters(p2)),
            usize,
            usize,
            c"hash_value(p1)",
            c"hash_value(p2)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            405
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_deoptimize_parameters(c"p1".p(), c"p3".p(), p1.p(), p3.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        406,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_3!(
            Ptr::to(&mut hash_value_deoptimize_parameters(p1)),
            Ptr::to(&mut hash_value_deoptimize_parameters(p3)),
            c"hash_value(p1)",
            c"hash_value(p3)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            407
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_deoptimize_parameters(c"p1".p(), c"p4".p(), p1.p(), p4.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        408,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_5!(
            Ptr::to(&mut hash_value_deoptimize_parameters(p1)),
            Ptr::to(&mut hash_value_deoptimize_parameters(p4)),
            c"hash_value(p1)",
            c"hash_value(p4)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            409
        );
    }
}

pub static COMMON_OPERATOR_TEST_DEOPTIMIZE_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_deoptimize_parameters_test_test_info() {
    *COMMON_OPERATOR_TEST_DEOPTIMIZE_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 397)).0), get_type_id_common_operator_test(), SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 397), SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 397), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestDeoptimizeParametersTest>(TestFactoryImpl::<CommonOperatorTestDeoptimizeParametersTest>::new_common_operator_test_deoptimize_parameters_test())).0).release().cast())
    };
}

impl CommonOperatorTestDeoptimizeParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_TEST_DEOPTIMIZE_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestDeoptimizeParametersTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestDeoptimizeParametersTest),
    pub delete: unsafe fn(*mut CommonOperatorTestDeoptimizeParametersTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestDeoptimizeParametersTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestDeoptimizeParametersTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestDeoptimizeParametersTest),
    pub setup: unsafe fn(*mut CommonOperatorTestDeoptimizeParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_DEOPTIMIZE_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestDeoptimizeParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestDeoptimizeParametersTestVtable {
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
pub struct CommonOperatorTestFrameStateInfoTest {
    pub base: CommonOperatorTest,
}

rt::derives!(CommonOperatorTestFrameStateInfoTest, base: CommonOperatorTest);

impl CommonOperatorTestFrameStateInfoTest {
    pub unsafe fn test_body(&self) {
        let function_info1 = self.common().create_frame_state_function_info(
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle_2::new(),
            Handle_2::new(),
        );
        let function_info2 = self.common().create_frame_state_function_info(
            FrameStateType::ConstructInvokeStub,
            0,
            0,
            0,
            Handle_2::new(),
            Handle_2::new(),
        );
        let function_info3 = self.common().create_frame_state_function_info(
            FrameStateType::UnoptimizedFunction,
            1,
            0,
            0,
            Handle_2::new(),
            Handle_2::new(),
        );
        let state1 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info1);
        let state2 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info1);
        let state3 = FrameStateInfo::new(BytecodeOffset::new(2), OutputFrameStateCombine::ignore(), function_info1);
        let state4 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info2);
        let state5 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info3);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_5::<FrameStateInfo>(c"state1".p(), c"state2".p(), state1.p(), state2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        432,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut hash_value_frame_state_info(state1.p())),
            Ptr::to(&mut hash_value_frame_state_info(state2.p())),
            usize,
            usize,
            c"hash_value(state1)",
            c"hash_value(state2)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            433
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_frame_state_info(c"state1".p(), c"state3".p(), state1.p(), state3.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        434,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_frame_state_info(c"state1".p(), c"state4".p(), state1.p(), state4.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        435,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_frame_state_info(c"state1".p(), c"state5".p(), state1.p(), state5.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".p(),
                        436,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut hash_value_frame_state_info(state1.p())),
            Ptr::to(&mut hash_value_frame_state_info(state5.p())),
            usize,
            usize,
            c"hash_value(state1)",
            c"hash_value(state5)",
            c"../../test/unittests/compiler/common-operator-unittest.cc",
            437
        );
    }
}

pub static COMMON_OPERATOR_TEST_FRAME_STATE_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_frame_state_info_test_test_info() {
    *COMMON_OPERATOR_TEST_FRAME_STATE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"FrameStateInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 412)).0), get_type_id_common_operator_test(), SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 412), SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-unittest.cc".p(), 412), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorTestFrameStateInfoTest>(TestFactoryImpl::<CommonOperatorTestFrameStateInfoTest>::new_common_operator_test_frame_state_info_test())).0).release().cast())
    };
}

impl CommonOperatorTestFrameStateInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_TEST_FRAME_STATE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFrameStateInfoTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorTestFrameStateInfoTest),
    pub delete: unsafe fn(*mut CommonOperatorTestFrameStateInfoTest),
    pub set_up: unsafe fn(*mut CommonOperatorTestFrameStateInfoTest),
    pub tear_down: unsafe fn(*mut CommonOperatorTestFrameStateInfoTest),
    pub test_body: unsafe fn(*mut CommonOperatorTestFrameStateInfoTest),
    pub setup: unsafe fn(*mut CommonOperatorTestFrameStateInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_TEST_FRAME_STATE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTestFrameStateInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorTestFrameStateInfoTestVtable {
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
