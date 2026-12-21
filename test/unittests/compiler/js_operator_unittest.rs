// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-operator-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::tuple::{TupleImplUsize, TupleParamGenerator, make_tuple};
use crate::src::base::flags::Flags;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{OpShl, Operator, OperatorProperty};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterfaceVtable, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name,
};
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
            JSOperatorBuilder::to_number_plain as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToNumber,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData },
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
            JSOperatorBuilder::to_string_plain as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToString,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData },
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
            JSOperatorBuilder::to_name_plain as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToName,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData },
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
            JSOperatorBuilder::to_object_plain as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSToObject,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Foldable as u8, _of: PhantomData },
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
            JSOperatorBuilder::create_plain as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::JSCreate,
        properties: Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: PhantomData },
        value_input_count: 2,
        frame_state_input_count: 1,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 2,
    },
]);

pub unsafe fn print_shared_operator(os: Ptr<ostream>, sop: Ptr<SharedOperator>) -> Ptr<ostream> {
    print_str(os, IrOpcode::mnemonic(sop.opcode))
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<SharedOperator>>: op_shl(os: Self, sop: Ptr<SharedOperator>) -> Self = print_shared_operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest {
    pub base_with_zone_mixin: TestWithZone,
    pub base_with_param_interface: WithParamInterface<SharedOperator>,
}

rt::derives!(JSSharedOperatorTest, base_with_zone_mixin: TestWithZone);

impl JSSharedOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *rt::base_after!(self.p(), TestWithZone, WithParamInterface<SharedOperator>).m() =
            WithParamInterface::<SharedOperator>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TestWithZone, WithParamInterface<SharedOperator>).destroy();
        TestWithZone::destroy(self);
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
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSSharedOperatorTestVtable {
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
        offset_to_top: -(offset_of!(JSSharedOperatorTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTest, base_with_param_interface))
                    .cast::<JSSharedOperatorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTest, base_with_param_interface))
                    .cast::<JSSharedOperatorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(JSSharedOperatorTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestInstancesAreGloballySharedTest {
    pub base: JSSharedOperatorTest,
}

rt::derives!(JSSharedOperatorTestInstancesAreGloballySharedTest, base: JSSharedOperatorTest);

impl JSSharedOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(&self) {
        let sop = WithParamInterface::<SharedOperator>::get_param();
        rt::local!(javascript1 = JSOperatorBuilder::construct(self.zone()));
        rt::local!(javascript2 = JSOperatorBuilder::construct(self.zone()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"(javascript1.*sop.constructor)()".p(), c"(javascript2.*sop.constructor)()".p(), Ptr::to(&mut Ptr::new(sop.constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript1)(sop.constructor.adjust(javascript1).raw()))), Ptr::to(&mut Ptr::new(sop.constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript2)(sop.constructor.adjust(javascript2).raw())))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                    66,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = JSSharedOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl JSSharedOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(&self) { JSSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_js_shared_operator_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"JSSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        62,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"JSSharedOperatorTest".p(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        62,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        JSSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSSharedOperatorTestInstancesAreGloballySharedTestVtable {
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
        offset_to_top: -(offset_of!(JSSharedOperatorTestInstancesAreGloballySharedTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestInstancesAreGloballySharedTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestInstancesAreGloballySharedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestInstancesAreGloballySharedTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestInstancesAreGloballySharedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            JSSharedOperatorTestInstancesAreGloballySharedTest,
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
pub struct JSSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub base: JSSharedOperatorTest,
}

rt::derives!(JSSharedOperatorTestNumberOfInputsAndOutputsTest, base: JSSharedOperatorTest);

impl JSSharedOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
        let sop = WithParamInterface::<SharedOperator>::get_param();
        let op = Ptr::new(sop.constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
            sop.constructor.adjust(javascript).raw(),
        ));
        let context_input_count: i32 = 1;
        expect_eq!(
            sop.value_input_count.p(),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"sop.value_input_count",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            76
        );
        expect_eq!(
            context_input_count.p(),
            Ptr::to(&mut OperatorProperties::get_context_input_count(op)),
            i32,
            i32,
            c"context_input_count",
            c"OperatorProperties::GetContextInputCount(op)",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            77
        );
        expect_eq!(
            sop.frame_state_input_count.p(),
            Ptr::to(&mut OperatorProperties::get_frame_state_input_count(op)),
            i32,
            i32,
            c"sop.frame_state_input_count",
            c"OperatorProperties::GetFrameStateInputCount(op)",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            79
        );
        expect_eq!(
            sop.effect_input_count.p(),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"sop.effect_input_count",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            80
        );
        expect_eq!(
            sop.control_input_count.p(),
            Ptr::to(&mut op.control_input_count()),
            i32,
            i32,
            c"sop.control_input_count",
            c"op->ControlInputCount()",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            81
        );
        expect_eq!(Ptr::to(&mut sop.value_input_count.wrapping_add(context_input_count).wrapping_add(sop.frame_state_input_count).wrapping_add(sop.effect_input_count).wrapping_add(sop.control_input_count)), Ptr::to(&mut OperatorProperties::get_total_input_count(op)), i32, i32, c"sop.value_input_count + context_input_count + sop.frame_state_input_count + sop.effect_input_count + sop.control_input_count", c"OperatorProperties::GetTotalInputCount(op)", c"../../test/unittests/compiler/js-operator-unittest.cc", 85);
        expect_eq!(
            sop.value_output_count.p(),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"sop.value_output_count",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            87
        );
        expect_eq!(
            sop.effect_output_count.p(),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"sop.effect_output_count",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            88
        );
        expect_eq_2!(
            sop.control_output_count.p(),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"sop.control_output_count",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            89
        );
    }
}

pub static JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_js_shared_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        JSSharedOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl JSSharedOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(&self) { JSSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_js_shared_operator_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"JSSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        70,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"JSSharedOperatorTest".p(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        70,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        JSSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSSharedOperatorTestNumberOfInputsAndOutputsTestVtable {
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
        offset_to_top: -(offset_of!(JSSharedOperatorTestNumberOfInputsAndOutputsTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestNumberOfInputsAndOutputsTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestNumberOfInputsAndOutputsTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            JSSharedOperatorTestNumberOfInputsAndOutputsTest,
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
pub struct JSSharedOperatorTestOpcodeIsCorrectTest {
    pub base: JSSharedOperatorTest,
}

rt::derives!(JSSharedOperatorTestOpcodeIsCorrectTest, base: JSSharedOperatorTest);

impl JSSharedOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
        let sop = WithParamInterface::<SharedOperator>::get_param();
        let op = Ptr::new(sop.constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
            sop.constructor.adjust(javascript).raw(),
        ));
        expect_eq_2!(
            sop.opcode.p(),
            Ptr::to(&mut op.opcode()),
            IrOpcodeValue,
            u16,
            c"sop.opcode",
            c"op->opcode()",
            c"../../test/unittests/compiler/js-operator-unittest.cc",
            97
        );
    }
}

pub static JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_js_shared_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        JSSharedOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl JSSharedOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(&self) { JSSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_js_shared_operator_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"JSSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        93,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"JSSharedOperatorTest".p(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        93,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        JSSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSSharedOperatorTestOpcodeIsCorrectTestVtable {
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
        offset_to_top: -(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestOpcodeIsCorrectTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestOpcodeIsCorrectTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(JSSharedOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTestPropertiesTest {
    pub base: JSSharedOperatorTest,
}

rt::derives!(JSSharedOperatorTestPropertiesTest, base: JSSharedOperatorTest);

impl JSSharedOperatorTestPropertiesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
        let sop = WithParamInterface::<SharedOperator>::get_param();
        let op = Ptr::new(sop.constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
            sop.constructor.adjust(javascript).raw(),
        ));
        expect_eq_2!(sop.properties.p(), Ptr::to(&mut op.properties()), Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>, c"sop.properties", c"op->properties()", c"../../test/unittests/compiler/js-operator-unittest.cc", 105);
    }
}

pub static JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_js_shared_operator_test_properties_test_gtest_registering_dummy() {
    *JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        JSSharedOperatorTestPropertiesTest::add_to_registry();
}

impl JSSharedOperatorTestPropertiesTest {
    #[inline]
    pub unsafe fn destroy(&self) { JSSharedOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_js_shared_operator_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"JSSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        101,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"JSSharedOperatorTest".p(),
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
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        101,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        JSSharedOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSSharedOperatorTestPropertiesTestVtable {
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
        offset_to_top: -(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SharedOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestPropertiesTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                    .cast::<JSSharedOperatorTestPropertiesTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(JSSharedOperatorTestPropertiesTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_js_operator_test_js_shared_operator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<SharedOperator>,
) {
    gtest_js_operator_test_js_shared_operator_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_js_operator_test_js_shared_operator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<SharedOperator>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<SharedOperator>>>);
        {
            rt::temp!(t_2, ParamGenerator<SharedOperator>);
            values_in::<SharedOperator, 5>(t_2.p(), SHARED_OPERATORS.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_js_operator_test_js_shared_operator_test_eval_generator_plain(
    p0: *mut ParamGenerator<SharedOperator>,
) {
    gtest_js_operator_test_js_shared_operator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_js_operator_test_js_shared_operator_test_eval_generator_(ret: Ptr<ParamGenerator<SharedOperator>>) {
    values_in::<_, 5>(ret, SHARED_OPERATORS.p());
}

pub static GTEST_JS_OPERATOR_TEST_JS_SHARED_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_js_operator_test_js_shared_operator_test_dummy() {
    *GTEST_JS_OPERATOR_TEST_JS_SHARED_OPERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_js_shared_operator_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"JSSharedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        109,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"JSOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_js_operator_test_js_shared_operator_test_eval_generator_plain),
                Some(gtest_js_operator_test_js_shared_operator_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/js-operator-unittest.cc".p(),
                109,
            )
    };
}
