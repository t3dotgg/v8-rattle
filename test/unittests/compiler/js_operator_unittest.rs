// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-operator-unittest.cc

use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::basic_string;
use crate::lib::tuple::{make_tuple_param_generator_move, tuple};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::flags::Flags;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, default_param_name,
};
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
    pub frame_state_input_count: i32,
    pub effect_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
    pub effect_output_count: i32,
    pub control_output_count: i32,
}

pub static SHARED_OPERATORS: rt::Const<[SharedOperator; 5]> = rt::Const::new([
    SharedOperator {
        constructor: rt::MemberFn::new(
            JSOperatorBuilder::to_number as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToNumber,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::NoProperties as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 1,
        frame_state_input_count: 1,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 2,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            JSOperatorBuilder::to_string as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToString,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::NoProperties as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 1,
        frame_state_input_count: 1,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 2,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            JSOperatorBuilder::to_name as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToName,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::NoProperties as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 1,
        frame_state_input_count: 1,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 2,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            JSOperatorBuilder::to_object as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToObject,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::Foldable as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 1,
        frame_state_input_count: 1,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 2,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            JSOperatorBuilder::create as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSCreate,
        properties: Flags::<OperatorProperty, u8, u8> {
            mask: OperatorProperty::NoProperties as u8,
            _of: std::marker::PhantomData,
        },
        value_input_count: 2,
        frame_state_input_count: 1,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 2,
    },
]);

pub unsafe fn print_shared_operator(os: *mut basic_ostream, sop: *const SharedOperator) -> *mut basic_ostream {
    print_str(os, IrOpcode::mnemonic((*sop).opcode))
}

impl PrintOpcode<*const SharedOperator> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, sop: *const SharedOperator) -> Self { print_shared_operator(os, sop) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest {
    pub base_with_zone_mixin: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub base_with_param_interface: WithParamInterface_2<SharedOperator>,
}

impl JSSharedOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        (*this).base_with_param_interface = WithParamInterface_2::<SharedOperator>::new();
        *(this as *mut *const rt::Table) = &raw const JS_SHARED_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const JS_SHARED_OPERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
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
pub struct JSSharedOperatorTestVtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTest),
    pub delete: unsafe fn(*mut JSSharedOperatorTest),
    pub set_up: unsafe fn(*mut JSSharedOperatorTest),
    pub tear_down: unsafe fn(*mut JSSharedOperatorTest),
    pub test_body: unsafe fn(*mut JSSharedOperatorTest),
    pub setup: unsafe fn(*mut JSSharedOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_SHARED_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTestVtable>,
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSSharedOperatorTestVtable {
            destroy: JSSharedOperatorTest::destroy,
            delete: |p0| unsafe {
                JSSharedOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(JSSharedOperatorTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                JSSharedOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTest, base_with_param_interface))
                        as *mut JSSharedOperatorTest,
                )
            },
            delete: |p0| unsafe {
                JSSharedOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTest, base_with_param_interface))
                        as *mut JSSharedOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTest, base_with_param_interface)) as *mut rt::c_void
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestInstancesAreGloballySharedTest {
    pub base: JSSharedOperatorTest,
}

impl JSSharedOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        rt::local!(
            javascript1 = JSOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        rt::local!(
            javascript2 = JSOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"(javascript1.*sop.constructor)()".as_ptr(),
                c"(javascript2.*sop.constructor)()".as_ptr(),
                &(*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript1)(
                    (*sop).constructor.adjust(javascript1),
                ),
                &(*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript2)(
                    (*sop).constructor.adjust(javascript2),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        66,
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
    *GTEST_REGISTERING_DUMMY.p() = JSSharedOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl JSSharedOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSSharedOperatorTest::destroy(this as *mut JSSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<JSSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_js_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"JSSharedOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            62,
                        );
                        t_2.live()
                    },
                ),
                c"JSSharedOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        62,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSSharedOperatorTest::construct(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestInstancesAreGloballySharedTestVtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTestInstancesAreGloballySharedTest),
    pub delete: unsafe fn(*mut JSSharedOperatorTestInstancesAreGloballySharedTest),
    pub set_up: unsafe fn(*mut JSSharedOperatorTestInstancesAreGloballySharedTest),
    pub tear_down: unsafe fn(*mut JSSharedOperatorTestInstancesAreGloballySharedTest),
    pub test_body: unsafe fn(*mut JSSharedOperatorTestInstancesAreGloballySharedTest),
    pub setup: unsafe fn(*mut JSSharedOperatorTestInstancesAreGloballySharedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTestInstancesAreGloballySharedTestVtable>,
    rt::VTable<WithParamInterface<SharedOperator>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: JSSharedOperatorTestInstancesAreGloballySharedTestVtable {
                destroy: JSSharedOperatorTestInstancesAreGloballySharedTest::destroy,
                delete: |p0| unsafe {
                    JSSharedOperatorTestInstancesAreGloballySharedTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: JSSharedOperatorTestInstancesAreGloballySharedTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                JSSharedOperatorTestInstancesAreGloballySharedTest,
                base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<SharedOperator> {
                destroy: |p0| unsafe {
                    JSSharedOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                        as *mut JSSharedOperatorTestInstancesAreGloballySharedTest)
                },
                delete: |p0| unsafe {
                    JSSharedOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                        as *mut JSSharedOperatorTestInstancesAreGloballySharedTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub base: JSSharedOperatorTest,
}

impl JSSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            javascript = JSOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
                (*sop).constructor.adjust(javascript),
            );
        let context_input_count: i32 = 1;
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        76,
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
                c"context_input_count".as_ptr(),
                c"OperatorProperties::GetContextInputCount(op)".as_ptr(),
                &raw const context_input_count,
                &OperatorProperties::get_context_input_count(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        77,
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
                c"sop.frame_state_input_count".as_ptr(),
                c"OperatorProperties::GetFrameStateInputCount(op)".as_ptr(),
                &raw const (*sop).frame_state_input_count,
                &OperatorProperties::get_frame_state_input_count(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        79,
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        80,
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"sop.value_input_count + context_input_count + sop.frame_state_input_count + sop.effect_input_count + sop.control_input_count".as_ptr(), c"OperatorProperties::GetTotalInputCount(op)".as_ptr(), &(*sop).value_input_count.wrapping_add(context_input_count).wrapping_add((*sop).frame_state_input_count).wrapping_add((*sop).effect_input_count).wrapping_add((*sop).control_input_count), &OperatorProperties::get_total_input_count(op));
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        85,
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        87,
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_js_shared_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p() =
        JSSharedOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl JSSharedOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSSharedOperatorTest::destroy(this as *mut JSSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<JSSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_js_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"JSSharedOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            70,
                        );
                        t_2.live()
                    },
                ),
                c"JSSharedOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        70,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSSharedOperatorTest::construct(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestNumberOfInputsAndOutputsTestVtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub delete: unsafe fn(*mut JSSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub set_up: unsafe fn(*mut JSSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub tear_down: unsafe fn(*mut JSSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub test_body: unsafe fn(*mut JSSharedOperatorTestNumberOfInputsAndOutputsTest),
    pub setup: unsafe fn(*mut JSSharedOperatorTestNumberOfInputsAndOutputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTestNumberOfInputsAndOutputsTestVtable>,
    rt::VTable<WithParamInterface<SharedOperator>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: JSSharedOperatorTestNumberOfInputsAndOutputsTestVtable {
                destroy: JSSharedOperatorTestNumberOfInputsAndOutputsTest::destroy,
                delete: |p0| unsafe {
                    JSSharedOperatorTestNumberOfInputsAndOutputsTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: JSSharedOperatorTestNumberOfInputsAndOutputsTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                JSSharedOperatorTestNumberOfInputsAndOutputsTest,
                base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<SharedOperator> {
                destroy: |p0| unsafe {
                    JSSharedOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                        as *mut JSSharedOperatorTestNumberOfInputsAndOutputsTest)
                },
                delete: |p0| unsafe {
                    JSSharedOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                        as *mut JSSharedOperatorTestNumberOfInputsAndOutputsTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestOpcodeIsCorrectTest {
    pub base: JSSharedOperatorTest,
}

impl JSSharedOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            javascript = JSOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
                (*sop).constructor.adjust(javascript),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_js_shared_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p() =
        JSSharedOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl JSSharedOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSSharedOperatorTest::destroy(this as *mut JSSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<JSSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_js_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"JSSharedOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            93,
                        );
                        t_2.live()
                    },
                ),
                c"JSSharedOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        93,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSSharedOperatorTest::construct(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestOpcodeIsCorrectTestVtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTestOpcodeIsCorrectTest),
    pub delete: unsafe fn(*mut JSSharedOperatorTestOpcodeIsCorrectTest),
    pub set_up: unsafe fn(*mut JSSharedOperatorTestOpcodeIsCorrectTest),
    pub tear_down: unsafe fn(*mut JSSharedOperatorTestOpcodeIsCorrectTest),
    pub test_body: unsafe fn(*mut JSSharedOperatorTestOpcodeIsCorrectTest),
    pub setup: unsafe fn(*mut JSSharedOperatorTestOpcodeIsCorrectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTestOpcodeIsCorrectTestVtable>,
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSSharedOperatorTestOpcodeIsCorrectTestVtable {
            destroy: JSSharedOperatorTestOpcodeIsCorrectTest::destroy,
            delete: |p0| unsafe {
                JSSharedOperatorTestOpcodeIsCorrectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JSSharedOperatorTestOpcodeIsCorrectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                JSSharedOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut JSSharedOperatorTestOpcodeIsCorrectTest,
                )
            },
            delete: |p0| unsafe {
                JSSharedOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut JSSharedOperatorTestOpcodeIsCorrectTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestPropertiesTest {
    pub base: JSSharedOperatorTest,
}

impl JSSharedOperatorTestPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            javascript = JSOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let sop = WithParamInterface_2::<SharedOperator>::get_param();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
                (*sop).constructor.adjust(javascript),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_js_shared_operator_test_properties_test_gtest_registering_dummy() {
    *JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY.p() =
        JSSharedOperatorTestPropertiesTest::add_to_registry();
}

impl JSSharedOperatorTestPropertiesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSSharedOperatorTest::destroy(this as *mut JSSharedOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<JSSharedOperatorTest, SharedOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_js_shared_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"JSSharedOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            101,
                        );
                        t_2.live()
                    },
                ),
                c"JSSharedOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        101,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSSharedOperatorTest::construct(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestPropertiesTestVtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTestPropertiesTest),
    pub delete: unsafe fn(*mut JSSharedOperatorTestPropertiesTest),
    pub set_up: unsafe fn(*mut JSSharedOperatorTestPropertiesTest),
    pub tear_down: unsafe fn(*mut JSSharedOperatorTestPropertiesTest),
    pub test_body: unsafe fn(*mut JSSharedOperatorTestPropertiesTest),
    pub setup: unsafe fn(*mut JSSharedOperatorTestPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTestPropertiesTestVtable>,
    rt::VTable<WithParamInterface<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSSharedOperatorTestPropertiesTestVtable {
            destroy: JSSharedOperatorTestPropertiesTest::destroy,
            delete: |p0| unsafe {
                JSSharedOperatorTestPropertiesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JSSharedOperatorTestPropertiesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SharedOperator> {
            destroy: |p0| unsafe {
                JSSharedOperatorTestPropertiesTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut JSSharedOperatorTestPropertiesTest,
                )
            },
            delete: |p0| unsafe {
                JSSharedOperatorTestPropertiesTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut JSSharedOperatorTestPropertiesTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_js_operator_test_js_shared_operator_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<SharedOperator>,
) {
    if always_false() {
        let mut t = rt::room!(tuple<ParamGenerator<SharedOperator>>);
        {
            rt::temp!(t_2, ParamGenerator<SharedOperator>);
            values_in::<SharedOperator, 5>(t_2.p(), SHARED_OPERATORS.p());
            make_tuple_param_generator_move::<SharedOperator>(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<SharedOperator>(ret, info);
}

pub unsafe fn gtest_js_operator_test_js_shared_operator_test_eval_generator_(ret: *mut ParamGenerator<SharedOperator>) {
    values_in::<SharedOperator, 5>(ret, SHARED_OPERATORS.p());
}

pub static GTEST_JS_OPERATOR_TEST_JS_SHARED_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_js_operator_test_js_shared_operator_test_dummy() {
    *GTEST_JS_OPERATOR_TEST_JS_SHARED_OPERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<JSSharedOperatorTest, SharedOperator>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_js_shared_operator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"JSSharedOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        109,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(t_4.p(), c"JSOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_js_operator_test_js_shared_operator_test_eval_generator_),
            Some(gtest_js_operator_test_js_shared_operator_test_eval_generate_name_),
            c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
            109,
        )
    };
}
