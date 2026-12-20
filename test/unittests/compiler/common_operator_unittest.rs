// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/common-operator-unittest.cc

use crate::lib::memory::{
    UniquePtrCommonOperatorTestBeginRegionTest, UniquePtrCommonOperatorTestBranchTest,
    UniquePtrCommonOperatorTestDeoptimizeParametersTest, UniquePtrCommonOperatorTestEndTest,
    UniquePtrCommonOperatorTestFinishRegionTest, UniquePtrCommonOperatorTestFloat32ConstantTest,
    UniquePtrCommonOperatorTestFloat64ConstantTest, UniquePtrCommonOperatorTestFrameStateInfoTest,
    UniquePtrCommonOperatorTestIfValueTest, UniquePtrCommonOperatorTestNumberConstantTest,
    UniquePtrCommonOperatorTestProjectionTest, UniquePtrCommonOperatorTestReturnTest,
    UniquePtrCommonOperatorTestSelectTest, UniquePtrCommonOperatorTestSwitchTest, allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::basic_string;
use crate::lib::tuple::{make_tuple_param_generator_move, tuple};
use crate::src::base::address_region::PrintOpcode;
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
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpHash, OpHashF32, OpHashF64, Operator, OperatorProperty, OperatorVtable,
    op_parameter,
};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_deoptimize_parameters, cmp_helper_ne_frame_state_info, cmp_helper_ne_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_common_operator_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{
    assert_pred2_helper_f32, assert_pred2_helper_f64,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, default_param_name,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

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

pub unsafe fn print_shared_operator(os: *mut basic_ostream, fop: *const SharedOperator) -> *mut basic_ostream {
    print_str(os, IrOpcode::mnemonic((*fop).opcode))
}

impl PrintOpcode<*const SharedOperator> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, fop: *const SharedOperator) -> Self { print_shared_operator(os, fop) }
}

pub static SHARED_OPERATORS: rt::Const<[SharedOperator; 7]> = rt::Const::new([
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::dead as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::Dead,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Foldable as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 0,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_true as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfTrue,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Kontrol as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_false as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfFalse,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Kontrol as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_success as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfSuccess,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Kontrol as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::if_exception as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::IfException,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Kontrol as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 0,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::throw as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::Throw,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Kontrol as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 0,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::terminate as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::Terminate,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Kontrol as u8,
            _of: std::marker::PhantomData,
        },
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
    pub base_with_zone_mixin: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub base_with_param_interface: WithParamInterface_2<SharedOperator>,
}

impl CommonSharedOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        (*this).base_with_param_interface = WithParamInterface_2::<SharedOperator>::new();
        *(this as *mut *const rt::Table) = &raw const COMMON_SHARED_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const COMMON_SHARED_OPERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<SharedOperator>::destroy(&raw mut (*this).base_with_param_interface);
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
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
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTestVtable {
            destroy: CommonSharedOperatorTest::destroy,
            delete: |p0| unsafe {
                CommonSharedOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CommonSharedOperatorTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(CommonSharedOperatorTest, base_with_param_interface))
                        as *mut CommonSharedOperatorTest,
                )
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(CommonSharedOperatorTest, base_with_param_interface))
                        as *mut CommonSharedOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(CommonSharedOperatorTest, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestInstancesAreGloballySharedTest {
    pub base: CommonSharedOperatorTest,
}

impl CommonSharedOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        rt::local!(
            common1 = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        rt::local!(
            common2 = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"(common1.*sop.constructor)()".as_ptr(),
                c"(common2.*sop.constructor)()".as_ptr(),
                &(*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common1)(
                    (*sop).constructor.adjust(common1),
                ),
                &(*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common2)(
                    (*sop).constructor.adjust(common2),
                ),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = CommonSharedOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl CommonSharedOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonSharedOperatorTest::destroy(this as *mut CommonSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<CommonSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_common_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"CommonSharedOperatorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            68,
                        );
                        t_2.live()
                    },
                ),
                c"CommonSharedOperatorTest".as_ptr(),
                c"InstancesAreGloballyShared".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, SharedOperator>>())
                        as *mut TestMetaFactoryVtable<Self, SharedOperator>,
                    TestMetaFactoryVtable::<Self, SharedOperator>::new(),
                ) as *mut TestMetaFactoryBase<SharedOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        68,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonSharedOperatorTest::construct(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTestInstancesAreGloballySharedTestVtable {
            destroy: CommonSharedOperatorTestInstancesAreGloballySharedTest::destroy,
            delete: |p0| unsafe {
                CommonSharedOperatorTestInstancesAreGloballySharedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonSharedOperatorTestInstancesAreGloballySharedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTestInstancesAreGloballySharedTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                ))
                    as *mut CommonSharedOperatorTestInstancesAreGloballySharedTest)
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                ))
                    as *mut CommonSharedOperatorTestInstancesAreGloballySharedTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub base: CommonSharedOperatorTest,
}

impl CommonSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
                (*sop).constructor.adjust(common),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sop.value_input_count".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &raw const (*sop).value_input_count,
                &Operator::value_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sop.effect_input_count".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &raw const (*sop).effect_input_count,
                &Operator::effect_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sop.control_input_count".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &raw const (*sop).control_input_count,
                &Operator::control_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sop.value_input_count + sop.effect_input_count + sop.control_input_count".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &(*sop)
                    .value_input_count
                    .wrapping_add((*sop).effect_input_count)
                    .wrapping_add((*sop).control_input_count),
                &OperatorProperties::get_total_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sop.value_output_count".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &raw const (*sop).value_output_count,
                &Operator::value_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sop.effect_output_count".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &raw const (*sop).effect_output_count,
                &Operator::effect_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sop.control_output_count".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &raw const (*sop).control_output_count,
                &Operator::control_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_common_shared_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p() =
        CommonSharedOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl CommonSharedOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonSharedOperatorTest::destroy(this as *mut CommonSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<CommonSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_common_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"CommonSharedOperatorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            76,
                        );
                        t_2.live()
                    },
                ),
                c"CommonSharedOperatorTest".as_ptr(),
                c"NumberOfInputsAndOutputs".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, SharedOperator>>())
                        as *mut TestMetaFactoryVtable<Self, SharedOperator>,
                    TestMetaFactoryVtable::<Self, SharedOperator>::new(),
                ) as *mut TestMetaFactoryBase<SharedOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        76,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonSharedOperatorTest::construct(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTestNumberOfInputsAndOutputsTestVtable {
            destroy: CommonSharedOperatorTestNumberOfInputsAndOutputsTest::destroy,
            delete: |p0| unsafe {
                CommonSharedOperatorTestNumberOfInputsAndOutputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonSharedOperatorTestNumberOfInputsAndOutputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                ))
                    as *mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest)
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                ))
                    as *mut CommonSharedOperatorTestNumberOfInputsAndOutputsTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestOpcodeIsCorrectTest {
    pub base: CommonSharedOperatorTest,
}

impl CommonSharedOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
                (*sop).constructor.adjust(common),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, u16>(
                &raw mut gtest_ar,
                c"sop.opcode".as_ptr(),
                c"op->opcode()".as_ptr(),
                &raw const (*sop).opcode,
                &Operator::opcode(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_common_shared_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p() =
        CommonSharedOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl CommonSharedOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonSharedOperatorTest::destroy(this as *mut CommonSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<CommonSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_common_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"CommonSharedOperatorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            94,
                        );
                        t_2.live()
                    },
                ),
                c"CommonSharedOperatorTest".as_ptr(),
                c"OpcodeIsCorrect".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, SharedOperator>>())
                        as *mut TestMetaFactoryVtable<Self, SharedOperator>,
                    TestMetaFactoryVtable::<Self, SharedOperator>::new(),
                ) as *mut TestMetaFactoryBase<SharedOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        94,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonSharedOperatorTest::construct(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTestOpcodeIsCorrectTestVtable {
            destroy: CommonSharedOperatorTestOpcodeIsCorrectTest::destroy,
            delete: |p0| unsafe {
                CommonSharedOperatorTestOpcodeIsCorrectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonSharedOperatorTestOpcodeIsCorrectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut CommonSharedOperatorTestOpcodeIsCorrectTest,
                )
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut CommonSharedOperatorTestOpcodeIsCorrectTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTestPropertiesTest {
    pub base: CommonSharedOperatorTest,
}

impl CommonSharedOperatorTestPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
                (*sop).constructor.adjust(common),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>>(
                &raw mut gtest_ar,
                c"sop.properties".as_ptr(),
                c"op->properties()".as_ptr(),
                &raw const (*sop).properties,
                &Operator::properties(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_common_shared_operator_test_properties_test_gtest_registering_dummy() {
    *COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY.p() =
        CommonSharedOperatorTestPropertiesTest::add_to_registry();
}

impl CommonSharedOperatorTestPropertiesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonSharedOperatorTest::destroy(this as *mut CommonSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<CommonSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_common_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"CommonSharedOperatorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            102,
                        );
                        t_2.live()
                    },
                ),
                c"CommonSharedOperatorTest".as_ptr(),
                c"Properties".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, SharedOperator>>())
                        as *mut TestMetaFactoryVtable<Self, SharedOperator>,
                    TestMetaFactoryVtable::<Self, SharedOperator>::new(),
                ) as *mut TestMetaFactoryBase<SharedOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        102,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonSharedOperatorTest::construct(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTestPropertiesTestVtable {
            destroy: CommonSharedOperatorTestPropertiesTest::destroy,
            delete: |p0| unsafe {
                CommonSharedOperatorTestPropertiesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonSharedOperatorTestPropertiesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTestPropertiesTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut CommonSharedOperatorTestPropertiesTest,
                )
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTestPropertiesTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut CommonSharedOperatorTestPropertiesTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(CommonSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_common_operator_test_common_shared_operator_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<SharedOperator>,
) {
    if always_false() {
        let mut t = rt::room!(tuple<ParamGenerator<SharedOperator>>);
        {
            rt::temp!(t_2, ParamGenerator<SharedOperator>);
            values_in::<SharedOperator, 7>(t_2.p(), SHARED_OPERATORS.p());
            make_tuple_param_generator_move::<SharedOperator>(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<SharedOperator>(ret, info);
}

pub unsafe fn gtest_common_operator_test_common_shared_operator_test_eval_generator_(
    ret: *mut ParamGenerator<SharedOperator>,
) {
    values_in::<SharedOperator, 7>(ret, SHARED_OPERATORS.p());
}

pub static GTEST_COMMON_OPERATOR_TEST_COMMON_SHARED_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_common_operator_test_common_shared_operator_test_dummy() {
    *GTEST_COMMON_OPERATOR_TEST_COMMON_SHARED_OPERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<CommonSharedOperatorTest, SharedOperator>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_common_shared_operator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"CommonSharedOperatorTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        110,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(
                    t_4.p(),
                    c"CommonOperatorTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_common_operator_test_common_shared_operator_test_eval_generator_),
            Some(gtest_common_operator_test_common_shared_operator_test_eval_generate_name_),
            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
            110,
        )
    };
}

// -----------------------------------------------------------------------------
// Other operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub common: CommonOperatorBuilder,
}

impl CommonOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const COMMON_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        CommonOperatorBuilder::construct(
            &raw mut (*this).common,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorTestVtable {
            destroy: CommonOperatorTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl CommonOperatorTestEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        for input_count in rt::values_in(INPUT_COUNTS.p()) {
            let mut input_count_done = false;
            while !input_count_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            172,
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<12>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"input_count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                input_count,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        let op = CommonOperatorBuilder::end(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            input_count,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<IrOpcodeValue, u16>(
                                &raw mut gtest_ar,
                                c"IrOpcode::kEnd".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcodeValue::End,
                                &Operator::opcode(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        174,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                                &raw mut gtest_ar,
                                c"Operator::kKontrol".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &OperatorProperty::Kontrol,
                                &Operator::properties(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        175,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::value_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        176,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectInputCount()".as_ptr(),
                                &0,
                                &Operator::effect_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        177,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<usize, u32>(
                                &raw mut gtest_ar,
                                c"input_count".as_ptr(),
                                c"static_cast<uint32_t>(op->ControlInputCount())".as_ptr(),
                                &raw const input_count,
                                &(Operator::control_input_count(op) as u32),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        178,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<usize, u32>(
                                &raw mut gtest_ar,
                                c"input_count".as_ptr(),
                                c"static_cast<uint32_t>( OperatorProperties::GetTotalInputCount(op))".as_ptr(),
                                &raw const input_count,
                                &(OperatorProperties::get_total_input_count(op) as u32),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        180,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueOutputCount()".as_ptr(),
                                &0,
                                &Operator::value_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        181,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectOutputCount()".as_ptr(),
                                &0,
                                &Operator::effect_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        182,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &0,
                                &Operator::control_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        183,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        input_count_done = true;
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrCommonOperatorTestEndTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"End".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        171,
                    );
                    t_2.live()
                },
                get_type_id_common_operator_test(),
                SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    171,
                ),
                SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    171,
                ),
                UniquePtrCommonOperatorTestEndTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestEndTest>>(
                        TestFactoryImplVtable::<CommonOperatorTestEndTest>::new_common_operator_test_end_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CommonOperatorTestEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorTestEndTestVtable {
            destroy: CommonOperatorTestEndTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorTestEndTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonOperatorTestEndTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestReturnTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        for input_count in rt::values_in(ARGUMENTS.p()) {
            let mut input_count_done = false;
            while !input_count_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            189,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<12>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"input_count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                input_count,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        let op = CommonOperatorBuilder::return_(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            input_count,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<IrOpcodeValue, u16>(
                                &raw mut gtest_ar,
                                c"IrOpcode::kReturn".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcodeValue::Return,
                                &Operator::opcode(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        191,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                                &raw mut gtest_ar,
                                c"Operator::kNoThrow".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &OperatorProperty::NoThrow,
                                &Operator::properties(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        192,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"input_count + 1".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &input_count.wrapping_add(1),
                                &Operator::value_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        193,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->EffectInputCount()".as_ptr(),
                                &1,
                                &Operator::effect_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        194,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ControlInputCount()".as_ptr(),
                                &1,
                                &Operator::control_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        195,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"3 + input_count".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &3i32.wrapping_add(input_count),
                                &OperatorProperties::get_total_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        196,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueOutputCount()".as_ptr(),
                                &0,
                                &Operator::value_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        197,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectOutputCount()".as_ptr(),
                                &0,
                                &Operator::effect_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        198,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &1,
                                &Operator::control_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        199,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        input_count_done = true;
                    }
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_return_test_test_info() {
    *COMMON_OPERATOR_TEST_RETURN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Return".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrCommonOperatorTestReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestReturnTest>>(
                    TestFactoryImplVtable::<CommonOperatorTestReturnTest>::new_common_operator_test_return_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorTestReturnTestVtable {
            destroy: CommonOperatorTestReturnTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorTestReturnTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonOperatorTestReturnTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestBranchTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestBranchTest {
    pub unsafe fn test_body(this: *mut Self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            205,
                            Message::shl_3::<BranchHint>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"hint\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                hint,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !hint_done {
                        let op = CommonOperatorBuilder::branch(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            hint,
                            BranchSemantics::Unspecified,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<IrOpcodeValue, u16>(
                                &raw mut gtest_ar,
                                c"IrOpcode::kBranch".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcodeValue::Branch,
                                &Operator::opcode(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        207,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                                &raw mut gtest_ar,
                                c"Operator::kKontrol".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &OperatorProperty::Kontrol,
                                &Operator::properties(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        208,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<BranchHint, BranchHint>(
                                &raw mut gtest_ar,
                                c"hint".as_ptr(),
                                c"BranchHintOf(op)".as_ptr(),
                                &raw const hint,
                                &branch_hint_of(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        209,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &1,
                                &Operator::value_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        210,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectInputCount()".as_ptr(),
                                &0,
                                &Operator::effect_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        211,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ControlInputCount()".as_ptr(),
                                &1,
                                &Operator::control_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        212,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"2".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &2,
                                &OperatorProperties::get_total_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        213,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueOutputCount()".as_ptr(),
                                &0,
                                &Operator::value_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        214,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectOutputCount()".as_ptr(),
                                &0,
                                &Operator::effect_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        215,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"2".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &2,
                                &Operator::control_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        216,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        hint_done = true;
                    }
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_BRANCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_branch_test_test_info() {
    *COMMON_OPERATOR_TEST_BRANCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestBranchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Branch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    204,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                204,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                204,
            ),
            UniquePtrCommonOperatorTestBranchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestBranchTest>>(
                    TestFactoryImplVtable::<CommonOperatorTestBranchTest>::new_common_operator_test_branch_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestBranchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_BRANCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorTestBranchTestVtable {
            destroy: CommonOperatorTestBranchTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorTestBranchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonOperatorTestBranchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestSwitchTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        for cases in rt::values_in(CASES.p()) {
            let mut cases_done = false;
            while !cases_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            222,
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"cases\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                cases,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !cases_done {
                        let op = CommonOperatorBuilder::switch(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            cases,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<IrOpcodeValue, u16>(
                                &raw mut gtest_ar,
                                c"IrOpcode::kSwitch".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcodeValue::Switch,
                                &Operator::opcode(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        224,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                                &raw mut gtest_ar,
                                c"Operator::kKontrol".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &OperatorProperty::Kontrol,
                                &Operator::properties(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        225,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &1,
                                &Operator::value_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        226,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectInputCount()".as_ptr(),
                                &0,
                                &Operator::effect_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        227,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ControlInputCount()".as_ptr(),
                                &1,
                                &Operator::control_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        228,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"2".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &2,
                                &OperatorProperties::get_total_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        229,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueOutputCount()".as_ptr(),
                                &0,
                                &Operator::value_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        230,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectOutputCount()".as_ptr(),
                                &0,
                                &Operator::effect_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        231,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"static_cast<int>(cases)".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &(cases as i32),
                                &Operator::control_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        232,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        cases_done = true;
                    }
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_switch_test_test_info() {
    *COMMON_OPERATOR_TEST_SWITCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestSwitchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Switch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    221,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                221,
            ),
            UniquePtrCommonOperatorTestSwitchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestSwitchTest>>(
                    TestFactoryImplVtable::<CommonOperatorTestSwitchTest>::new_common_operator_test_switch_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_SWITCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorTestSwitchTestVtable {
            destroy: CommonOperatorTestSwitchTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorTestSwitchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonOperatorTestSwitchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestIfValueTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestIfValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        for value in rt::values_in(INT32_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            238,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !value_done {
                        for order in rt::values_in(INT32_VALUES.p()) {
                            let mut order_done = false;
                            while !order_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            239,
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<6>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"order\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                order,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !order_done {
                                        let op = CommonOperatorBuilder::if_value(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            value,
                                            order,
                                            BranchHint::None,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<IrOpcodeValue, u16>(
                                                &raw mut gtest_ar,
                                                c"IrOpcode::kIfValue".as_ptr(),
                                                c"op->opcode()".as_ptr(),
                                                &IrOpcodeValue::IfValue,
                                                &Operator::opcode(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        241,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                                                &raw mut gtest_ar,
                                                c"Operator::kKontrol".as_ptr(),
                                                c"op->properties()".as_ptr(),
                                                &OperatorProperty::Kontrol,
                                                &Operator::properties(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        242,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare_6::<IfValueParameters>(
                                                &raw mut gtest_ar,
                                                c"IfValueParameters(value, order)".as_ptr(),
                                                c"IfValueParametersOf(op)".as_ptr(),
                                                &IfValueParameters::new(value, order, BranchHint::None),
                                                if_value_parameters_of(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        243,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->ValueInputCount()".as_ptr(),
                                                &0,
                                                &Operator::value_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        244,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->EffectInputCount()".as_ptr(),
                                                &0,
                                                &Operator::effect_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        245,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"1".as_ptr(),
                                                c"op->ControlInputCount()".as_ptr(),
                                                &1,
                                                &Operator::control_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        246,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"1".as_ptr(),
                                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                                &1,
                                                &OperatorProperties::get_total_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        247,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->ValueOutputCount()".as_ptr(),
                                                &0,
                                                &Operator::value_output_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        248,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->EffectOutputCount()".as_ptr(),
                                                &0,
                                                &Operator::effect_output_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        249,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"1".as_ptr(),
                                                c"op->ControlOutputCount()".as_ptr(),
                                                &1,
                                                &Operator::control_output_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        250,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        order_done = true;
                                    }
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        // Specific test for a regression in the IfValueParameters operator==.
        check!(
            !eq_if_value_parameters(
                &IfValueParameters::new(0, 0, BranchHint::None),
                &IfValueParameters::new(1, 0, BranchHint::None)
            ),
            c"!(IfValueParameters(0, 0) == IfValueParameters(1, 0))"
        );
        check!(
            !eq_if_value_parameters(
                &IfValueParameters::new(0, 0, BranchHint::None),
                &IfValueParameters::new(0, 1, BranchHint::None)
            ),
            c"!(IfValueParameters(0, 0) == IfValueParameters(0, 1))"
        );
        check!(
            !eq_if_value_parameters(
                &IfValueParameters::new(0, 1, BranchHint::False),
                &IfValueParameters::new(0, 1, BranchHint::True)
            ),
            c"!(IfValueParameters(0, 1, BranchHint::kFalse) == IfValueParameters(0, 1, BranchHint::kTrue))"
        );
    }
}

pub static COMMON_OPERATOR_TEST_IF_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_if_value_test_test_info() {
    *COMMON_OPERATOR_TEST_IF_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestIfValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrCommonOperatorTestIfValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestIfValueTest>>(
                    TestFactoryImplVtable::<CommonOperatorTestIfValueTest>::new_common_operator_test_if_value_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestIfValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_IF_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorTestIfValueTestVtable {
            destroy: CommonOperatorTestIfValueTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorTestIfValueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonOperatorTestIfValueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestSelectTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestSelectTest {
    pub unsafe fn test_body(this: *mut Self) {
        for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
            let mut rep_done = false;
            while !rep_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            270,
                            Message::shl_3::<MachineRepresentation>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<4>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"rep\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                rep,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !rep_done {
                        for hint in rt::values_in(BRANCH_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            271,
                                            Message::shl_3::<BranchHint>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<5>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"hint\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let op = CommonOperatorBuilder::select(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            rep,
                                            hint,
                                            BranchSemantics::Unspecified,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<IrOpcodeValue, u16>(
                                                &raw mut gtest_ar,
                                                c"IrOpcode::kSelect".as_ptr(),
                                                c"op->opcode()".as_ptr(),
                                                &IrOpcodeValue::Select,
                                                &Operator::opcode(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        273,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                                                &raw mut gtest_ar,
                                                c"Operator::kPure".as_ptr(),
                                                c"op->properties()".as_ptr(),
                                                &OperatorProperty::Pure,
                                                &Operator::properties(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        274,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<MachineRepresentation, MachineRepresentation>(
                                                &raw mut gtest_ar,
                                                c"rep".as_ptr(),
                                                c"SelectParametersOf(op).representation()".as_ptr(),
                                                &raw const rep,
                                                &(*select_parameters_of(op)).representation(),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        275,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<BranchHint, BranchHint>(
                                                &raw mut gtest_ar,
                                                c"hint".as_ptr(),
                                                c"SelectParametersOf(op).hint()".as_ptr(),
                                                &raw const hint,
                                                &(*select_parameters_of(op)).hint(),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        276,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"3".as_ptr(),
                                                c"op->ValueInputCount()".as_ptr(),
                                                &3,
                                                &Operator::value_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        277,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->EffectInputCount()".as_ptr(),
                                                &0,
                                                &Operator::effect_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        278,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->ControlInputCount()".as_ptr(),
                                                &0,
                                                &Operator::control_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        279,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"3".as_ptr(),
                                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                                &3,
                                                &OperatorProperties::get_total_input_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        280,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"1".as_ptr(),
                                                c"op->ValueOutputCount()".as_ptr(),
                                                &1,
                                                &Operator::value_output_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        281,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->EffectOutputCount()".as_ptr(),
                                                &0,
                                                &Operator::effect_output_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        282,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->ControlOutputCount()".as_ptr(),
                                                &0,
                                                &Operator::control_output_count(op),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        283,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        rep_done = true;
                    }
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_SELECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_select_test_test_info() {
    *COMMON_OPERATOR_TEST_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Select".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                262,
            ),
            UniquePtrCommonOperatorTestSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestSelectTest>>(
                    TestFactoryImplVtable::<CommonOperatorTestSelectTest>::new_common_operator_test_select_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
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
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_SELECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorTestSelectTestVtable {
            destroy: CommonOperatorTestSelectTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorTestSelectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CommonOperatorTestSelectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFloat32ConstantTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestFloat32ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for value in rt::values_in(FLOAT_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            290,
                            Message::shl::<f32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !value_done {
                        let op = CommonOperatorBuilder::float32_constant(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            value,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            assert_pred2_helper_f32(
                                &raw mut gtest_ar,
                                c"base::bit_equal_to<float>()".as_ptr(),
                                c"value".as_ptr(),
                                c"OpParameter<float>(op)".as_ptr(),
                                rt::zeroed!(BitEqualToF32),
                                &raw const value,
                                op_parameter::<f32, OpEqualToF32, OpHashF32>(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        292,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::value_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        293,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &0,
                                &OperatorProperties::get_total_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        294,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &0,
                                &Operator::control_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        295,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectOutputCount()".as_ptr(),
                                &0,
                                &Operator::effect_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        296,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ValueOutputCount()".as_ptr(),
                                &1,
                                &Operator::value_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        297,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for v1 in rt::values_in(FLOAT_VALUES.p()) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            299,
                            Message::shl::<f32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !v1_done {
                        for v2 in rt::values_in(FLOAT_VALUES.p()) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            300,
                                            Message::shl::<f32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !v2_done {
                                        let op1 = CommonOperatorBuilder::float32_constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v1,
                                        );
                                        let op2 = CommonOperatorBuilder::float32_constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v2,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<bool, bool>(
                                                &raw mut gtest_ar,
                                                c"base::bit_cast<uint32_t>(v1) == base::bit_cast<uint32_t>(v2)"
                                                    .as_ptr(),
                                                c"op1->Equals(op2)".as_ptr(),
                                                &(bit_cast::<f32, u32>(&raw const v1)
                                                    == bit_cast::<f32, u32>(&raw const v2)),
                                                &((**(op1 as *const *const OperatorVtable)).equals)(op1, op2),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        304,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_FLOAT32_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_float32_constant_test_test_info() {
    *COMMON_OPERATOR_TEST_FLOAT32_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestFloat32ConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float32Constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                289,
            ),
            UniquePtrCommonOperatorTestFloat32ConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestFloat32ConstantTest>>(TestFactoryImplVtable::<CommonOperatorTestFloat32ConstantTest>::new_common_operator_test_float32_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestFloat32ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_FLOAT32_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestFloat32ConstantTestVtable {
        destroy: CommonOperatorTestFloat32ConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestFloat32ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestFloat32ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFloat64ConstantTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestFloat64ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for at_1 in rt::each_in(FLOAT_VALUES.p()) {
            let value = *at_1 as f64;
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            311,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !value_done {
                        let op = CommonOperatorBuilder::float64_constant(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            value,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            assert_pred2_helper_f64(
                                &raw mut gtest_ar,
                                c"base::bit_equal_to<double>()".as_ptr(),
                                c"value".as_ptr(),
                                c"OpParameter<Float64>(op).get_scalar()".as_ptr(),
                                rt::zeroed!(BitEqualToF64),
                                &raw const value,
                                &Float64::get_scalar(op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(op)),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        314,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::value_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        315,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &0,
                                &OperatorProperties::get_total_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        316,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &0,
                                &Operator::control_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        317,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectOutputCount()".as_ptr(),
                                &0,
                                &Operator::effect_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        318,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ValueOutputCount()".as_ptr(),
                                &1,
                                &Operator::value_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        319,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for at_2 in rt::each_in(FLOAT_VALUES.p()) {
            let v1 = *at_2 as f64;
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            321,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !v1_done {
                        for at_3 in rt::each_in(FLOAT_VALUES.p()) {
                            let v2 = *at_3 as f64;
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            322,
                                            Message::shl::<f64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !v2_done {
                                        let op1 = CommonOperatorBuilder::float64_constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v1,
                                        );
                                        let op2 = CommonOperatorBuilder::float64_constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v2,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<bool, bool>(
                                                &raw mut gtest_ar,
                                                c"base::bit_cast<uint64_t>(v1) == base::bit_cast<uint64_t>(v2)"
                                                    .as_ptr(),
                                                c"op1->Equals(op2)".as_ptr(),
                                                &(bit_cast::<f64, usize>(&raw const v1)
                                                    == bit_cast::<f64, usize>(&raw const v2)),
                                                &((**(op1 as *const *const OperatorVtable)).equals)(op1, op2),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        326,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_FLOAT64_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_float64_constant_test_test_info() {
    *COMMON_OPERATOR_TEST_FLOAT64_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestFloat64ConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float64Constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    310,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                310,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                310,
            ),
            UniquePtrCommonOperatorTestFloat64ConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestFloat64ConstantTest>>(TestFactoryImplVtable::<CommonOperatorTestFloat64ConstantTest>::new_common_operator_test_float64_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestFloat64ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_FLOAT64_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestFloat64ConstantTestVtable {
        destroy: CommonOperatorTestFloat64ConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestFloat64ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestFloat64ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestNumberConstantTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestNumberConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for at_1 in rt::each_in(FLOAT_VALUES.p()) {
            let value = *at_1 as f64;
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            333,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !value_done {
                        let op = CommonOperatorBuilder::number_constant(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            value,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            assert_pred2_helper_f64(
                                &raw mut gtest_ar,
                                c"base::bit_equal_to<double>()".as_ptr(),
                                c"value".as_ptr(),
                                c"OpParameter<double>(op)".as_ptr(),
                                rt::zeroed!(BitEqualToF64),
                                &raw const value,
                                op_parameter::<f64, OpEqualToF64, OpHashF64>(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        335,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::value_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        336,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &0,
                                &OperatorProperties::get_total_input_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        337,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &0,
                                &Operator::control_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        338,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->EffectOutputCount()".as_ptr(),
                                &0,
                                &Operator::effect_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        339,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ValueOutputCount()".as_ptr(),
                                &1,
                                &Operator::value_output_count(op),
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
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        340,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for at_2 in rt::each_in(FLOAT_VALUES.p()) {
            let v1 = *at_2 as f64;
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            342,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !v1_done {
                        for at_3 in rt::each_in(FLOAT_VALUES.p()) {
                            let v2 = *at_3 as f64;
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            343,
                                            Message::shl::<f64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !v2_done {
                                        let op1 = CommonOperatorBuilder::number_constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v1,
                                        );
                                        let op2 = CommonOperatorBuilder::number_constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v2,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<bool, bool>(
                                                &raw mut gtest_ar,
                                                c"base::bit_cast<uint64_t>(v1) == base::bit_cast<uint64_t>(v2)"
                                                    .as_ptr(),
                                                c"op1->Equals(op2)".as_ptr(),
                                                &(bit_cast::<f64, usize>(&raw const v1)
                                                    == bit_cast::<f64, usize>(&raw const v2)),
                                                &((**(op1 as *const *const OperatorVtable)).equals)(op1, op2),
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
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        347,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_number_constant_test_test_info() {
    *COMMON_OPERATOR_TEST_NUMBER_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestNumberConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    332,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                332,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                332,
            ),
            UniquePtrCommonOperatorTestNumberConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestNumberConstantTest>>(TestFactoryImplVtable::<CommonOperatorTestNumberConstantTest>::new_common_operator_test_number_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestNumberConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_NUMBER_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestNumberConstantTestVtable {
        destroy: CommonOperatorTestNumberConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestNumberConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestNumberConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestBeginRegionTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestBeginRegionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let op = CommonOperatorBuilder::begin_region(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            RegionObservability::Observable,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
                &Operator::effect_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        357,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &1,
                &OperatorProperties::get_total_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::control_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &1,
                &Operator::effect_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &0,
                &Operator::value_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let op = CommonOperatorBuilder::begin_region(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            RegionObservability::NotObservable,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
                &Operator::effect_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &1,
                &OperatorProperties::get_total_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::control_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &1,
                &Operator::effect_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &0,
                &Operator::value_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_BEGIN_REGION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_begin_region_test_test_info() {
    *COMMON_OPERATOR_TEST_BEGIN_REGION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestBeginRegionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BeginRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrCommonOperatorTestBeginRegionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestBeginRegionTest>>(TestFactoryImplVtable::<CommonOperatorTestBeginRegionTest>::new_common_operator_test_begin_region_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestBeginRegionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_BEGIN_REGION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestBeginRegionTestVtable {
        destroy: CommonOperatorTestBeginRegionTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestBeginRegionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestBeginRegionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFinishRegionTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestFinishRegionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let op = CommonOperatorBuilder::finish_region(CommonOperatorTest::common(this as *mut CommonOperatorTest));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &1,
                &Operator::value_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        376,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
                &Operator::effect_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &2,
                &OperatorProperties::get_total_input_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::control_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &1,
                &Operator::effect_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &1,
                &Operator::value_output_count(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_FINISH_REGION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_finish_region_test_test_info() {
    *COMMON_OPERATOR_TEST_FINISH_REGION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestFinishRegionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinishRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    374,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                374,
            ),
            UniquePtrCommonOperatorTestFinishRegionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestFinishRegionTest>>(TestFactoryImplVtable::<CommonOperatorTestFinishRegionTest>::new_common_operator_test_finish_region_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestFinishRegionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_FINISH_REGION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestFinishRegionTestVtable {
        destroy: CommonOperatorTestFinishRegionTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestFinishRegionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestFinishRegionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestProjectionTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestProjectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut index_i: usize = 0;
        while index_i <= 3 {
            let mut index_done = false;
            while !index_done {
                let index = index_i;
                while !index_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                385,
                                Message::shl::<usize>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<6>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"index\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    index,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !index_done {
                            let op = CommonOperatorBuilder::projection(
                                CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                index,
                            );
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<usize, usize>(
                                    &raw mut gtest_ar,
                                    c"index".as_ptr(),
                                    c"ProjectionIndexOf(op)".as_ptr(),
                                    &raw const index,
                                    &projection_index_of(op),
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
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            387,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"1".as_ptr(),
                                    c"op->ValueInputCount()".as_ptr(),
                                    &1,
                                    &Operator::value_input_count(op),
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
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            388,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"1".as_ptr(),
                                    c"op->ControlInputCount()".as_ptr(),
                                    &1,
                                    &Operator::control_input_count(op),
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
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            389,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"2".as_ptr(),
                                    c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                    &2,
                                    &OperatorProperties::get_total_input_count(op),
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
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            390,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"0".as_ptr(),
                                    c"op->ControlOutputCount()".as_ptr(),
                                    &0,
                                    &Operator::control_output_count(op),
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
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            391,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"0".as_ptr(),
                                    c"op->EffectOutputCount()".as_ptr(),
                                    &0,
                                    &Operator::effect_output_count(op),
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
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            392,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<i32, i32>(
                                    &raw mut gtest_ar,
                                    c"1".as_ptr(),
                                    c"op->ValueOutputCount()".as_ptr(),
                                    &1,
                                    &Operator::value_output_count(op),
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
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            393,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            index_done = true;
                        }
                    }
                }
            }
            index_i += 1;
        }
    }
}

pub static COMMON_OPERATOR_TEST_PROJECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_projection_test_test_info() {
    *COMMON_OPERATOR_TEST_PROJECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestProjectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Projection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    384,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                384,
            ),
            UniquePtrCommonOperatorTestProjectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestProjectionTest>>(
                    TestFactoryImplVtable::<CommonOperatorTestProjectionTest>::new_common_operator_test_projection_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestProjectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_PROJECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestProjectionTestVtable {
        destroy: CommonOperatorTestProjectionTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestProjectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestProjectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestDeoptimizeParametersTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestDeoptimizeParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let feedback1 = FeedbackSource::new();
        rt::local!(feedback2 = FeedbackSource::construct(Handle::<FeedbackVector>::new(), FeedbackSlot::with_id(0)));
        let p1 = DeoptimizeParameters::new(DeoptimizeReason::NotASmi, feedback1);
        let p2 = DeoptimizeParameters::new(DeoptimizeReason::NotASmi, feedback1);
        let p3 = DeoptimizeParameters::new(DeoptimizeReason::WrongMap, feedback1);
        let p4 = DeoptimizeParameters::new(DeoptimizeReason::NotASmi, *feedback2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5::<DeoptimizeParameters>(
                &raw mut gtest_ar,
                c"p1".as_ptr(),
                c"p2".as_ptr(),
                &raw const p1,
                &raw const p2,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_value(p1)".as_ptr(),
                c"hash_value(p2)".as_ptr(),
                &hash_value_deoptimize_parameters(p1),
                &hash_value_deoptimize_parameters(p2),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_deoptimize_parameters(
                &raw mut gtest_ar,
                c"p1".as_ptr(),
                c"p3".as_ptr(),
                &raw const p1,
                &raw const p3,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(p1)".as_ptr(),
                c"hash_value(p3)".as_ptr(),
                &hash_value_deoptimize_parameters(p1),
                &hash_value_deoptimize_parameters(p3),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_deoptimize_parameters(
                &raw mut gtest_ar,
                c"p1".as_ptr(),
                c"p4".as_ptr(),
                &raw const p1,
                &raw const p4,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(p1)".as_ptr(),
                c"hash_value(p4)".as_ptr(),
                &hash_value_deoptimize_parameters(p1),
                &hash_value_deoptimize_parameters(p4),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_DEOPTIMIZE_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_deoptimize_parameters_test_test_info() {
    *COMMON_OPERATOR_TEST_DEOPTIMIZE_PARAMETERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestDeoptimizeParametersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    397,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                397,
            ),
            UniquePtrCommonOperatorTestDeoptimizeParametersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestDeoptimizeParametersTest>>(TestFactoryImplVtable::<CommonOperatorTestDeoptimizeParametersTest>::new_common_operator_test_deoptimize_parameters_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestDeoptimizeParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_DEOPTIMIZE_PARAMETERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestDeoptimizeParametersTestVtable {
        destroy: CommonOperatorTestDeoptimizeParametersTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestDeoptimizeParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestDeoptimizeParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTestFrameStateInfoTest {
    pub base: CommonOperatorTest,
}

impl CommonOperatorTestFrameStateInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function_info1 = CommonOperatorBuilder::create_frame_state_function_info(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let function_info2 = CommonOperatorBuilder::create_frame_state_function_info(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            FrameStateType::ConstructInvokeStub,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let function_info3 = CommonOperatorBuilder::create_frame_state_function_info(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            FrameStateType::UnoptimizedFunction,
            1,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let state1 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info1);
        let state2 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info1);
        let state3 = FrameStateInfo::new(BytecodeOffset::new(2), OutputFrameStateCombine::ignore(), function_info1);
        let state4 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info2);
        let state5 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::ignore(), function_info3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_6::<FrameStateInfo>(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state2".as_ptr(),
                &raw const state1,
                &raw const state2,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        432,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_value(state1)".as_ptr(),
                c"hash_value(state2)".as_ptr(),
                &hash_value_frame_state_info(&raw const state1),
                &hash_value_frame_state_info(&raw const state2),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        433,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_frame_state_info(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state3".as_ptr(),
                &raw const state1,
                &raw const state3,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_frame_state_info(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state4".as_ptr(),
                &raw const state1,
                &raw const state4,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_frame_state_info(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state5".as_ptr(),
                &raw const state1,
                &raw const state5,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_value(state1)".as_ptr(),
                c"hash_value(state5)".as_ptr(),
                &hash_value_frame_state_info(&raw const state1),
                &hash_value_frame_state_info(&raw const state5),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_TEST_FRAME_STATE_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_test_frame_state_info_test_test_info() {
    *COMMON_OPERATOR_TEST_FRAME_STATE_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorTestFrameStateInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FrameStateInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            get_type_id_common_operator_test(),
            SuiteApiResolver::<CommonOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<CommonOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                412,
            ),
            UniquePtrCommonOperatorTestFrameStateInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorTestFrameStateInfoTest>>(TestFactoryImplVtable::<CommonOperatorTestFrameStateInfoTest>::new_common_operator_test_frame_state_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTestFrameStateInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorTest::construct(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_TEST_FRAME_STATE_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonOperatorTest::destroy(this as *mut CommonOperatorTest); }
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
    type_info: std::ptr::null(),
    slots: CommonOperatorTestFrameStateInfoTestVtable {
        destroy: CommonOperatorTestFrameStateInfoTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorTestFrameStateInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorTestFrameStateInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
