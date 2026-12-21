// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-operator-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::tuple::{TupleImplUsize, TupleParamGenerator, make_tuple};
use crate::src::base::flags::{Flags, bitand_3, bitor};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::operator;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{OpShl, Operator, OperatorProperty};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{ElementAccess, SimplifiedOperatorBuilder, element_access_of};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::ByteArray;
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

// Pure operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PureOperator {
    pub constructor: rt::MemberFn,
    pub opcode: IrOpcodeValue,
    pub properties: Flags<OperatorProperty, u8>,
    pub value_input_count: i32,
}

pub unsafe fn print_pure_operator(os: Ptr<ostream>, pop: Ptr<PureOperator>) -> Ptr<ostream> {
    print_str(os, IrOpcode::mnemonic(pop.opcode))
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<PureOperator>>: op_shl(os: Self, pop: Ptr<PureOperator>) -> Self = print_pure_operator);

pub static PURE_OPERATORS: rt::Const<[PureOperator; 32]> = rt::Const::new([
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::boolean_not_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::BooleanNot,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_equal_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberEqual,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_less_than_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberLessThan,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_less_than_or_equal_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberLessThanOrEqual,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_add_plain as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberAdd,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_subtract_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberSubtract,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_multiply_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberMultiply,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_divide_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberDivide,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_modulus_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberModulus,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_bitwise_or_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberBitwiseOr,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_bitwise_xor_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberBitwiseXor,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_bitwise_and_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberBitwiseAnd,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_shift_left_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberShiftLeft,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_shift_right_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberShiftRight,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_shift_right_logical_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberShiftRightLogical,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_to_int32_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberToInt32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_to_uint32_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberToUint32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_signed_to_int32_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedSignedToInt32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_int32_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToInt32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_uint32_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToUint32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_float64_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToFloat64,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_int32_to_tagged_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeInt32ToTagged,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_uint32_to_tagged_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeUint32ToTagged,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_bit_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToBit,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_bit_to_tagged_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeBitToTagged,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_number_or_oddball_to_word32_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateNumberOrOddballToWord32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_number_or_oddball_or_hole_to_word32_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateNumberOrOddballOrHoleToWord32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_tagged_to_float64_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateTaggedToFloat64,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_tagged_to_bit_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateTaggedToBit,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::object_is_number_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ObjectIsNumber,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::object_is_receiver_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ObjectIsReceiver,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::object_is_smi_plain
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ObjectIsSmi,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData },
        value_input_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest {
    pub base_with_zone_mixin: TestWithZone,
    pub base_with_param_interface: WithParamInterface<PureOperator>,
}

rt::derives!(SimplifiedPureOperatorTest, base_with_zone_mixin: TestWithZone);

impl SimplifiedPureOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *rt::base_after!(self.p(), TestWithZone, WithParamInterface<PureOperator>).m() =
            WithParamInterface::<PureOperator>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TestWithZone, WithParamInterface<PureOperator>).destroy();
        TestWithZone::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub set_up: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub tear_down: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub test_body: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub setup: unsafe fn(*mut SimplifiedPureOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTestVtable>,
    rt::VTable<WithParamInterfaceVtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedPureOperatorTestVtable {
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
        offset_to_top: -(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<PureOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface))
                    .cast::<SimplifiedPureOperatorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface))
                    .cast::<SimplifiedPureOperatorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestInstancesAreGloballySharedTest {
    pub base: SimplifiedPureOperatorTest,
}

rt::derives!(SimplifiedPureOperatorTestInstancesAreGloballySharedTest, base: SimplifiedPureOperatorTest);

impl SimplifiedPureOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(&self) {
        let pop = WithParamInterface::<PureOperator>::get_param();
        rt::local!(simplified1 = SimplifiedOperatorBuilder::construct(self.zone()));
        rt::local!(simplified2 = SimplifiedOperatorBuilder::construct(self.zone()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"(simplified1.*pop.constructor)()".p(), c"(simplified2.*pop.constructor)()".p(), Ptr::to(&mut Ptr::new(pop.constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified1)(pop.constructor.adjust(simplified1).raw()))), Ptr::to(&mut Ptr::new(pop.constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified2)(pop.constructor.adjust(simplified2).raw())))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                    85,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = SimplifiedPureOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl SimplifiedPureOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedPureOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_pure_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"SimplifiedPureOperatorTest".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        81,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SimplifiedPureOperatorTest".p(),
                c"InstancesAreGloballyShared".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>())
                        .cast::<TestMetaFactory<Self, PureOperator>>(),
                    TestMetaFactory::<Self, PureOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        81,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedPureOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestInstancesAreGloballySharedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest),
    pub set_up: unsafe fn(*mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest),
    pub tear_down: unsafe fn(*mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest),
    pub test_body: unsafe fn(*mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest),
    pub setup:
        unsafe fn(*mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTestInstancesAreGloballySharedTestVtable>,
    rt::VTable<WithParamInterfaceVtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedPureOperatorTestInstancesAreGloballySharedTestVtable {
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
            SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<PureOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                    .cast::<SimplifiedPureOperatorTestInstancesAreGloballySharedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                    .cast::<SimplifiedPureOperatorTestInstancesAreGloballySharedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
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
pub struct SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest {
    pub base: SimplifiedPureOperatorTest,
}

rt::derives!(SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, base: SimplifiedPureOperatorTest);

impl SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(simplified = SimplifiedOperatorBuilder::construct(self.zone()));
        let pop = WithParamInterface::<PureOperator>::get_param();
        let op = Ptr::new(pop
            .constructor
            .get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
            pop.constructor.adjust(simplified).raw(),
        ));
        expect_eq!(
            pop.value_input_count.p(),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"pop.value_input_count",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            94
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"0",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            95
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_input_count()),
            i32,
            i32,
            c"0",
            c"op->ControlInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            96
        );
        expect_eq!(
            pop.value_input_count.p(),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"pop.value_input_count",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            97
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"1",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            99
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"0",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            100
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"0",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            101
        );
    }
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_pure_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedPureOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_pure_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"SimplifiedPureOperatorTest".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        89,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SimplifiedPureOperatorTest".p(),
                c"NumberOfInputsAndOutputs".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>())
                        .cast::<TestMetaFactory<Self, PureOperator>>(),
                    TestMetaFactory::<Self, PureOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        89,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedPureOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestNumberOfInputsAndOutputsTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest),
    pub set_up: unsafe fn(*mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest),
    pub tear_down: unsafe fn(*mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest),
    pub test_body: unsafe fn(*mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest),
    pub setup:
        unsafe fn(*mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTestVtable>,
    rt::VTable<WithParamInterfaceVtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedPureOperatorTestNumberOfInputsAndOutputsTestVtable {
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
            SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<PureOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                    .cast::<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                    .cast::<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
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
pub struct SimplifiedPureOperatorTestOpcodeIsCorrectTest {
    pub base: SimplifiedPureOperatorTest,
}

rt::derives!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base: SimplifiedPureOperatorTest);

impl SimplifiedPureOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(simplified = SimplifiedOperatorBuilder::construct(self.zone()));
        let pop = WithParamInterface::<PureOperator>::get_param();
        let op = Ptr::new(pop
            .constructor
            .get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
            pop.constructor.adjust(simplified).raw(),
        ));
        expect_eq_2!(
            pop.opcode.p(),
            Ptr::to(&mut op.opcode()),
            IrOpcodeValue,
            u16,
            c"pop.opcode",
            c"op->opcode()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            109
        );
    }
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_pure_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        SimplifiedPureOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl SimplifiedPureOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedPureOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_pure_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"SimplifiedPureOperatorTest".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        105,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SimplifiedPureOperatorTest".p(),
                c"OpcodeIsCorrect".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>())
                        .cast::<TestMetaFactory<Self, PureOperator>>(),
                    TestMetaFactory::<Self, PureOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        105,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedPureOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestOpcodeIsCorrectTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTestOpcodeIsCorrectTest),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTestOpcodeIsCorrectTest),
    pub set_up: unsafe fn(*mut SimplifiedPureOperatorTestOpcodeIsCorrectTest),
    pub tear_down: unsafe fn(*mut SimplifiedPureOperatorTestOpcodeIsCorrectTest),
    pub test_body: unsafe fn(*mut SimplifiedPureOperatorTestOpcodeIsCorrectTest),
    pub setup: unsafe fn(*mut SimplifiedPureOperatorTestOpcodeIsCorrectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTestOpcodeIsCorrectTestVtable>,
    rt::VTable<WithParamInterfaceVtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedPureOperatorTestOpcodeIsCorrectTestVtable {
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
        offset_to_top: -(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<PureOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<SimplifiedPureOperatorTestOpcodeIsCorrectTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<SimplifiedPureOperatorTestOpcodeIsCorrectTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestPropertiesTest {
    pub base: SimplifiedPureOperatorTest,
}

rt::derives!(SimplifiedPureOperatorTestPropertiesTest, base: SimplifiedPureOperatorTest);

impl SimplifiedPureOperatorTestPropertiesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(simplified = SimplifiedOperatorBuilder::construct(self.zone()));
        let pop = WithParamInterface::<PureOperator>::get_param();
        let op = Ptr::new(pop
            .constructor
            .get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
            pop.constructor.adjust(simplified).raw(),
        ));
        expect_eq_2!(pop.properties.p(), Ptr::to(&mut bitand_3(op.properties(), pop.properties)), Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>, c"pop.properties", c"op->properties() & pop.properties", c"../../test/unittests/compiler/simplified-operator-unittest.cc", 117);
    }
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_pure_operator_test_properties_test_gtest_registering_dummy() {
    *SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        SimplifiedPureOperatorTestPropertiesTest::add_to_registry();
}

impl SimplifiedPureOperatorTestPropertiesTest {
    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedPureOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_pure_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"SimplifiedPureOperatorTest".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        113,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SimplifiedPureOperatorTest".p(),
                c"Properties".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>())
                        .cast::<TestMetaFactory<Self, PureOperator>>(),
                    TestMetaFactory::<Self, PureOperator>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        113,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedPureOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestPropertiesTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTestPropertiesTest),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTestPropertiesTest),
    pub set_up: unsafe fn(*mut SimplifiedPureOperatorTestPropertiesTest),
    pub tear_down: unsafe fn(*mut SimplifiedPureOperatorTestPropertiesTest),
    pub test_body: unsafe fn(*mut SimplifiedPureOperatorTestPropertiesTest),
    pub setup: unsafe fn(*mut SimplifiedPureOperatorTestPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTestPropertiesTestVtable>,
    rt::VTable<WithParamInterfaceVtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedPureOperatorTestPropertiesTestVtable {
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
        offset_to_top: -(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<PureOperator> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface))
                    .cast::<SimplifiedPureOperatorTestPropertiesTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface))
                    .cast::<SimplifiedPureOperatorTestPropertiesTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_simplified_operator_test_simplified_pure_operator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<PureOperator>,
) {
    gtest_simplified_operator_test_simplified_pure_operator_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_simplified_operator_test_simplified_pure_operator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<PureOperator>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<PureOperator>>>);
        {
            rt::temp!(t_2, ParamGenerator<PureOperator>);
            values_in::<PureOperator, 32>(t_2.p(), PURE_OPERATORS.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_simplified_operator_test_simplified_pure_operator_test_eval_generator_plain(
    p0: *mut ParamGenerator<PureOperator>,
) {
    gtest_simplified_operator_test_simplified_pure_operator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_simplified_operator_test_simplified_pure_operator_test_eval_generator_(
    ret: Ptr<ParamGenerator<PureOperator>>,
) {
    values_in::<_, 32>(ret, PURE_OPERATORS.p());
}

pub static GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_PURE_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_simplified_operator_test_simplified_pure_operator_test_dummy() {
    *GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_PURE_OPERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_pure_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"SimplifiedPureOperatorTest".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        121,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"SimplifiedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Some(gtest_simplified_operator_test_simplified_pure_operator_test_eval_generator_plain),
                Some(gtest_simplified_operator_test_simplified_pure_operator_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                121,
            )
    };
}

// -----------------------------------------------------------------------------

// Element access operators.

pub static ELEMENT_ACCESSES: rt::Late<[ElementAccess; 23]> = rt::Late::zeroed();

pub unsafe fn start_element_accesses() {
    *ELEMENT_ACCESSES.start().m() = [
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            FixedArray::offset_of_data_start_fixed_array(),
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::FullWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::any(),
            MachineType::Int8(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::any(),
            MachineType::Int16(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::any(),
            MachineType::Int32(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::any(),
            MachineType::Uint8(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::any(),
            MachineType::Uint16(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::any(),
            MachineType::Uint32(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::signed32(),
            MachineType::Int8(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::unsigned32(),
            MachineType::Uint8(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::signed32(),
            MachineType::Int16(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::unsigned32(),
            MachineType::Uint16(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::signed32(),
            MachineType::Int32(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::unsigned32(),
            MachineType::Uint32(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::number(),
            MachineType::with_representation(MachineRepresentation::Float32, MachineSemantic::None),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::number(),
            MachineType::with_representation(MachineRepresentation::Float64, MachineSemantic::None),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::signed32(),
            MachineType::Int8(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::unsigned32(),
            MachineType::Uint8(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::signed32(),
            MachineType::Int16(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::unsigned32(),
            MachineType::Uint16(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::signed32(),
            MachineType::Int32(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::unsigned32(),
            MachineType::Uint32(),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::number(),
            MachineType::with_representation(MachineRepresentation::Float32, MachineSemantic::None),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::number(),
            MachineType::with_representation(MachineRepresentation::Float32, MachineSemantic::None),
            WriteBarrierKind::NoWriteBarrier,
        ),
    ];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest {
    pub base_with_zone_mixin: TestWithZone,
    pub base_with_param_interface: WithParamInterface<ElementAccess>,
}

rt::derives!(SimplifiedElementAccessOperatorTest, base_with_zone_mixin: TestWithZone);

impl SimplifiedElementAccessOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *rt::base_after!(self.p(), TestWithZone, WithParamInterface<ElementAccess>).m() =
            WithParamInterface::<ElementAccess>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TestWithZone, WithParamInterface<ElementAccess>).destroy();
        TestWithZone::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub delete: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub set_up: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub tear_down: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub test_body: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub setup: unsafe fn(*mut SimplifiedElementAccessOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedElementAccessOperatorTestVtable>,
    rt::VTable<WithParamInterfaceVtable<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedElementAccessOperatorTestVtable {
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
        offset_to_top: -(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<ElementAccess> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface))
                    .cast::<SimplifiedElementAccessOperatorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface))
                    .cast::<SimplifiedElementAccessOperatorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTestLoadElementTest {
    pub base: SimplifiedElementAccessOperatorTest,
}

rt::derives!(SimplifiedElementAccessOperatorTestLoadElementTest, base: SimplifiedElementAccessOperatorTest);

impl SimplifiedElementAccessOperatorTestLoadElementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(simplified = SimplifiedOperatorBuilder::construct(self.zone()));
        let access = WithParamInterface::<ElementAccess>::get_param();
        let op = simplified.load_element(access);
        expect_eq!(
            Ptr::to(&mut IrOpcodeValue::LoadElement),
            Ptr::to(&mut op.opcode()),
            IrOpcodeValue,
            u16,
            c"IrOpcode::kLoadElement",
            c"op->opcode()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            180
        );
        expect_eq!(Ptr::to(&mut bitor(operator::bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow), OperatorProperty::NoWrite)), Ptr::to(&mut op.properties()), Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>, c"Operator::kNoDeopt | Operator::kNoThrow | Operator::kNoWrite", c"op->properties()", c"../../test/unittests/compiler/simplified-operator-unittest.cc", 182);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_5::<ElementAccess>(c"access".p(), c"ElementAccessOf(op)".p(), access, element_access_of(op)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                        183,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"2",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            185
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"1",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            186
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.control_input_count()),
            i32,
            i32,
            c"1",
            c"op->ControlInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            187
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"4",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            188
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"1",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            190
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"1",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            191
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"0",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            192
        );
    }
}

pub static SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_element_access_operator_test_load_element_test_gtest_registering_dummy() {
    *SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        SimplifiedElementAccessOperatorTestLoadElementTest::add_to_registry();
}

impl SimplifiedElementAccessOperatorTestLoadElementTest {
    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedElementAccessOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_element_access_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"SimplifiedElementAccessOperatorTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        175,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SimplifiedElementAccessOperatorTest".p(),
                c"LoadElement".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, ElementAccess>>())
                        .cast::<TestMetaFactory<Self, ElementAccess>>(),
                    TestMetaFactory::<Self, ElementAccess>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        175,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedElementAccessOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTestLoadElementTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedElementAccessOperatorTestLoadElementTest),
    pub delete: unsafe fn(*mut SimplifiedElementAccessOperatorTestLoadElementTest),
    pub set_up: unsafe fn(*mut SimplifiedElementAccessOperatorTestLoadElementTest),
    pub tear_down: unsafe fn(*mut SimplifiedElementAccessOperatorTestLoadElementTest),
    pub test_body: unsafe fn(*mut SimplifiedElementAccessOperatorTestLoadElementTest),
    pub setup: unsafe fn(*mut SimplifiedElementAccessOperatorTestLoadElementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedElementAccessOperatorTestLoadElementTestVtable>,
    rt::VTable<WithParamInterfaceVtable<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedElementAccessOperatorTestLoadElementTestVtable {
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
        offset_to_top: -(offset_of!(SimplifiedElementAccessOperatorTestLoadElementTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<ElementAccess> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedElementAccessOperatorTestLoadElementTest, base.base_with_param_interface))
                    .cast::<SimplifiedElementAccessOperatorTestLoadElementTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimplifiedElementAccessOperatorTestLoadElementTest, base.base_with_param_interface))
                    .cast::<SimplifiedElementAccessOperatorTestLoadElementTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            SimplifiedElementAccessOperatorTestLoadElementTest,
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
pub struct SimplifiedElementAccessOperatorTestStoreElementTest {
    pub base: SimplifiedElementAccessOperatorTest,
}

rt::derives!(SimplifiedElementAccessOperatorTestStoreElementTest, base: SimplifiedElementAccessOperatorTest);

impl SimplifiedElementAccessOperatorTestStoreElementTest {
    pub unsafe fn test_body(&self) {
        rt::local!(simplified = SimplifiedOperatorBuilder::construct(self.zone()));
        let access = WithParamInterface::<ElementAccess>::get_param();
        let op = simplified.store_element(access);
        expect_eq!(
            Ptr::to(&mut IrOpcodeValue::StoreElement),
            Ptr::to(&mut op.opcode()),
            IrOpcodeValue,
            u16,
            c"IrOpcode::kStoreElement",
            c"op->opcode()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            201
        );
        expect_eq!(Ptr::to(&mut bitor(operator::bitor(OperatorProperty::NoDeopt, OperatorProperty::NoRead), OperatorProperty::NoThrow)), Ptr::to(&mut op.properties()), Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>, c"Operator::kNoDeopt | Operator::kNoRead | Operator::kNoThrow", c"op->properties()", c"../../test/unittests/compiler/simplified-operator-unittest.cc", 203);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_5::<ElementAccess>(c"access".p(), c"ElementAccessOf(op)".p(), access, element_access_of(op)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                        204,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"3",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            206
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"1",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            207
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.control_input_count()),
            i32,
            i32,
            c"1",
            c"op->ControlInputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            208
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"5",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            209
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"0",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            211
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"1",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            212
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"0",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/simplified-operator-unittest.cc",
            213
        );
    }
}

pub static SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_element_access_operator_test_store_element_test_gtest_registering_dummy() {
    *SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        SimplifiedElementAccessOperatorTestStoreElementTest::add_to_registry();
}

impl SimplifiedElementAccessOperatorTestStoreElementTest {
    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedElementAccessOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_element_access_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"SimplifiedElementAccessOperatorTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        196,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SimplifiedElementAccessOperatorTest".p(),
                c"StoreElement".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, ElementAccess>>())
                        .cast::<TestMetaFactory<Self, ElementAccess>>(),
                    TestMetaFactory::<Self, ElementAccess>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        196,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedElementAccessOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTestStoreElementTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedElementAccessOperatorTestStoreElementTest),
    pub delete: unsafe fn(*mut SimplifiedElementAccessOperatorTestStoreElementTest),
    pub set_up: unsafe fn(*mut SimplifiedElementAccessOperatorTestStoreElementTest),
    pub tear_down: unsafe fn(*mut SimplifiedElementAccessOperatorTestStoreElementTest),
    pub test_body: unsafe fn(*mut SimplifiedElementAccessOperatorTestStoreElementTest),
    pub setup:
        unsafe fn(*mut SimplifiedElementAccessOperatorTestStoreElementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedElementAccessOperatorTestStoreElementTestVtable>,
    rt::VTable<WithParamInterfaceVtable<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedElementAccessOperatorTestStoreElementTestVtable {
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
        offset_to_top: -(offset_of!(SimplifiedElementAccessOperatorTestStoreElementTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<ElementAccess> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        SimplifiedElementAccessOperatorTestStoreElementTest,
                        base.base_with_param_interface
                    ))
                    .cast::<SimplifiedElementAccessOperatorTestStoreElementTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        SimplifiedElementAccessOperatorTestStoreElementTest,
                        base.base_with_param_interface
                    ))
                    .cast::<SimplifiedElementAccessOperatorTestStoreElementTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            SimplifiedElementAccessOperatorTestStoreElementTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<ElementAccess>,
) {
    gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<ElementAccess>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<ElementAccess>>>);
        {
            rt::temp!(t_2, ParamGenerator<ElementAccess>);
            values_in::<ElementAccess, 23>(t_2.p(), ELEMENT_ACCESSES.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generator_plain(
    p0: *mut ParamGenerator<ElementAccess>,
) {
    gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generator_(
    ret: Ptr<ParamGenerator<ElementAccess>>,
) {
    values_in::<_, 23>(ret, ELEMENT_ACCESSES.p());
}

pub static GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_simplified_operator_test_simplified_element_access_operator_test_dummy() {
    *GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_simplified_element_access_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"SimplifiedElementAccessOperatorTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        218,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"SimplifiedOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Some(gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generator_plain),
                Some(gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/simplified-operator-unittest.cc".p(),
                218,
            )
    };
}
