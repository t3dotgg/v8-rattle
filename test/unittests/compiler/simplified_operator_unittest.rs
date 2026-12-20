// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-operator-unittest.cc

use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::basic_string;
use crate::lib::tuple::{make_tuple_param_generator_move, tuple};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::flags::{Flags, bitand, bitor};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::operator;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{ElementAccess, SimplifiedOperatorBuilder, element_access_of};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::ByteArray;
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

// Pure operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PureOperator {
    pub constructor: rt::MemberFn,
    pub opcode: IrOpcodeValue,
    pub properties: Flags<OperatorProperty, u8>,
    pub value_input_count: i32,
}

pub unsafe fn print_pure_operator(os: *mut basic_ostream, pop: *const PureOperator) -> *mut basic_ostream {
    print_str(os, IrOpcode::mnemonic((*pop).opcode))
}

impl PrintOpcode<*const PureOperator> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, pop: *const PureOperator) -> Self { print_pure_operator(os, pop) }
}

pub static PURE_OPERATORS: rt::Const<[PureOperator; 32]> = rt::Const::new([
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::boolean_not as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::BooleanNot,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_equal as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberEqual,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_less_than as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberLessThan,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_less_than_or_equal
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberLessThanOrEqual,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_add as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberAdd,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_subtract as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberSubtract,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_multiply as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberMultiply,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_divide as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberDivide,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_modulus as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberModulus,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_bitwise_or
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberBitwiseOr,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_bitwise_xor
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberBitwiseXor,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_bitwise_and
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberBitwiseAnd,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_shift_left
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberShiftLeft,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_shift_right
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberShiftRight,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_shift_right_logical
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberShiftRightLogical,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_to_int32 as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberToInt32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::number_to_uint32 as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::NumberToUint32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_signed_to_int32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedSignedToInt32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_int32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToInt32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_uint32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToUint32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_float64
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToFloat64,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_int32_to_tagged
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeInt32ToTagged,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_uint32_to_tagged
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeUint32ToTagged,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_tagged_to_bit
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeTaggedToBit,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::change_bit_to_tagged
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ChangeBitToTagged,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_number_or_oddball_to_word32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateNumberOrOddballToWord32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_number_or_oddball_or_hole_to_word32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateNumberOrOddballOrHoleToWord32,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_tagged_to_float64
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateTaggedToFloat64,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::truncate_tagged_to_bit
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::TruncateTaggedToBit,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::object_is_number as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ObjectIsNumber,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::object_is_receiver
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ObjectIsReceiver,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::object_is_smi as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcodeValue::ObjectIsSmi,
        properties: Flags::<OperatorProperty, u8, u8> { mask: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest {
    pub base_with_zone_mixin: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub base_with_param_interface: WithParamInterface_2<PureOperator>,
}

impl SimplifiedPureOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        (*this).base_with_param_interface = WithParamInterface_2::<PureOperator>::new();
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<PureOperator>::destroy(&raw mut (*this).base_with_param_interface);
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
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
    rt::VTable<WithParamInterface<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTestVtable {
            destroy: SimplifiedPureOperatorTest::destroy,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface))
                        as *mut SimplifiedPureOperatorTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface))
                        as *mut SimplifiedPureOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedPureOperatorTest, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestInstancesAreGloballySharedTest {
    pub base: SimplifiedPureOperatorTest,
}

impl SimplifiedPureOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let pop = WithParamInterface_2::<PureOperator>::get_param();
        rt::local!(
            simplified1 =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
        );
        rt::local!(
            simplified2 =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"(simplified1.*pop.constructor)()".as_ptr(),
                c"(simplified2.*pop.constructor)()".as_ptr(),
                &(*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified1)(
                    (*pop).constructor.adjust(simplified1),
                ),
                &(*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified2)(
                    (*pop).constructor.adjust(simplified2),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        85,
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
    *GTEST_REGISTERING_DUMMY.p() = SimplifiedPureOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl SimplifiedPureOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedPureOperatorTest::destroy(this as *mut SimplifiedPureOperatorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<SimplifiedPureOperatorTest, PureOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_pure_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"SimplifiedPureOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            81,
                        );
                        t_2.live()
                    },
                ),
                c"SimplifiedPureOperatorTest".as_ptr(),
                c"InstancesAreGloballyShared".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, PureOperator>>())
                        as *mut TestMetaFactoryVtable<Self, PureOperator>,
                    TestMetaFactoryVtable::<Self, PureOperator>::new(),
                ) as *mut TestMetaFactoryBase<PureOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        81,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedPureOperatorTest::construct(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTestInstancesAreGloballySharedTestVtable {
            destroy: SimplifiedPureOperatorTestInstancesAreGloballySharedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestInstancesAreGloballySharedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedPureOperatorTestInstancesAreGloballySharedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                ))
                    as *mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest)
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                ))
                    as *mut SimplifiedPureOperatorTestInstancesAreGloballySharedTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest {
    pub base: SimplifiedPureOperatorTest,
}

impl SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            simplified =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
        );
        let pop = WithParamInterface_2::<PureOperator>::get_param();
        let op: *const Operator =
            (*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
                (*pop).constructor.adjust(simplified),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"pop.value_input_count".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &raw const (*pop).value_input_count,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        94,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        95,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        96,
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
                c"pop.value_input_count".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &raw const (*pop).value_input_count,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        97,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        99,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        100,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_pure_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p() =
        SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedPureOperatorTest::destroy(this as *mut SimplifiedPureOperatorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<SimplifiedPureOperatorTest, PureOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_pure_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"SimplifiedPureOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            89,
                        );
                        t_2.live()
                    },
                ),
                c"SimplifiedPureOperatorTest".as_ptr(),
                c"NumberOfInputsAndOutputs".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, PureOperator>>())
                        as *mut TestMetaFactoryVtable<Self, PureOperator>,
                    TestMetaFactoryVtable::<Self, PureOperator>::new(),
                ) as *mut TestMetaFactoryBase<PureOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        89,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedPureOperatorTest::construct(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTestNumberOfInputsAndOutputsTestVtable {
            destroy: SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest::destroy,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                ))
                    as *mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest)
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                ))
                    as *mut SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestOpcodeIsCorrectTest {
    pub base: SimplifiedPureOperatorTest,
}

impl SimplifiedPureOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            simplified =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
        );
        let pop = WithParamInterface_2::<PureOperator>::get_param();
        let op: *const Operator =
            (*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
                (*pop).constructor.adjust(simplified),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, u16>(
                &raw mut gtest_ar,
                c"pop.opcode".as_ptr(),
                c"op->opcode()".as_ptr(),
                &raw const (*pop).opcode,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_pure_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p() =
        SimplifiedPureOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl SimplifiedPureOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedPureOperatorTest::destroy(this as *mut SimplifiedPureOperatorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<SimplifiedPureOperatorTest, PureOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_pure_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"SimplifiedPureOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            105,
                        );
                        t_2.live()
                    },
                ),
                c"SimplifiedPureOperatorTest".as_ptr(),
                c"OpcodeIsCorrect".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, PureOperator>>())
                        as *mut TestMetaFactoryVtable<Self, PureOperator>,
                    TestMetaFactoryVtable::<Self, PureOperator>::new(),
                ) as *mut TestMetaFactoryBase<PureOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        105,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedPureOperatorTest::construct(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTestOpcodeIsCorrectTestVtable {
            destroy: SimplifiedPureOperatorTestOpcodeIsCorrectTest::destroy,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestOpcodeIsCorrectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedPureOperatorTestOpcodeIsCorrectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut SimplifiedPureOperatorTestOpcodeIsCorrectTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut SimplifiedPureOperatorTestOpcodeIsCorrectTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTestPropertiesTest {
    pub base: SimplifiedPureOperatorTest,
}

impl SimplifiedPureOperatorTestPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            simplified =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
        );
        let pop = WithParamInterface_2::<PureOperator>::get_param();
        let op: *const Operator =
            (*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
                (*pop).constructor.adjust(simplified),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>>(
                &raw mut gtest_ar,
                c"pop.properties".as_ptr(),
                c"op->properties() & pop.properties".as_ptr(),
                &raw const (*pop).properties,
                &bitand::<OperatorProperty>(Operator::properties(op), (*pop).properties),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_pure_operator_test_properties_test_gtest_registering_dummy() {
    *SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_GTEST_REGISTERING_DUMMY.p() =
        SimplifiedPureOperatorTestPropertiesTest::add_to_registry();
}

impl SimplifiedPureOperatorTestPropertiesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedPureOperatorTest::destroy(this as *mut SimplifiedPureOperatorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<SimplifiedPureOperatorTest, PureOperator>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_pure_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"SimplifiedPureOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            113,
                        );
                        t_2.live()
                    },
                ),
                c"SimplifiedPureOperatorTest".as_ptr(),
                c"Properties".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, PureOperator>>())
                        as *mut TestMetaFactoryVtable<Self, PureOperator>,
                    TestMetaFactoryVtable::<Self, PureOperator>::new(),
                ) as *mut TestMetaFactoryBase<PureOperator>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        113,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedPureOperatorTest::construct(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTestPropertiesTestVtable {
            destroy: SimplifiedPureOperatorTestPropertiesTest::destroy,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestPropertiesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedPureOperatorTestPropertiesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTestPropertiesTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut SimplifiedPureOperatorTestPropertiesTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTestPropertiesTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut SimplifiedPureOperatorTestPropertiesTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedPureOperatorTestPropertiesTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_simplified_operator_test_simplified_pure_operator_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<PureOperator>,
) {
    if always_false() {
        let mut t = rt::room!(tuple<ParamGenerator<PureOperator>>);
        {
            rt::temp!(t_2, ParamGenerator<PureOperator>);
            values_in::<PureOperator, 32>(t_2.p(), PURE_OPERATORS.p());
            make_tuple_param_generator_move::<PureOperator>(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<PureOperator>(ret, info);
}

pub unsafe fn gtest_simplified_operator_test_simplified_pure_operator_test_eval_generator_(
    ret: *mut ParamGenerator<PureOperator>,
) {
    values_in::<PureOperator, 32>(ret, PURE_OPERATORS.p());
}

pub static GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_PURE_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_simplified_operator_test_simplified_pure_operator_test_dummy() {
    *GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_PURE_OPERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<SimplifiedPureOperatorTest, PureOperator>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_pure_operator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"SimplifiedPureOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        121,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(
                    t_4.p(),
                    c"SimplifiedOperatorTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_simplified_operator_test_simplified_pure_operator_test_eval_generator_),
            Some(gtest_simplified_operator_test_simplified_pure_operator_test_eval_generate_name_),
            c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
            121,
        )
    };
}

// -----------------------------------------------------------------------------

// Element access operators.

pub static ELEMENT_ACCESSES: rt::Late<[ElementAccess; 23]> = rt::Late::zeroed();

pub unsafe fn start_element_accesses() {
    *ELEMENT_ACCESSES.start() = [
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
            MachineType::new_2(MachineRepresentation::Float32, MachineSemantic::None),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::UntaggedBase,
            0,
            Type::number(),
            MachineType::new_2(MachineRepresentation::Float64, MachineSemantic::None),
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
            MachineType::new_2(MachineRepresentation::Float32, MachineSemantic::None),
            WriteBarrierKind::NoWriteBarrier,
        ),
        ElementAccess::new(
            BaseTaggedness::TaggedBase,
            ByteArray::offset_of_data_start(),
            Type::number(),
            MachineType::new_2(MachineRepresentation::Float32, MachineSemantic::None),
            WriteBarrierKind::NoWriteBarrier,
        ),
    ];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest {
    pub base_with_zone_mixin: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub base_with_param_interface: WithParamInterface_2<ElementAccess>,
}

impl SimplifiedElementAccessOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        (*this).base_with_param_interface = WithParamInterface_2::<ElementAccess>::new();
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<ElementAccess>::destroy(&raw mut (*this).base_with_param_interface);
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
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
    rt::VTable<WithParamInterface<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedElementAccessOperatorTestVtable {
            destroy: SimplifiedElementAccessOperatorTest::destroy,
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<ElementAccess> {
            destroy: |p0| unsafe {
                SimplifiedElementAccessOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface))
                        as *mut SimplifiedElementAccessOperatorTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface))
                        as *mut SimplifiedElementAccessOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedElementAccessOperatorTest, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTestLoadElementTest {
    pub base: SimplifiedElementAccessOperatorTest,
}

impl SimplifiedElementAccessOperatorTestLoadElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            simplified =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
        );
        let access = WithParamInterface_2::<ElementAccess>::get_param();
        let op = SimplifiedOperatorBuilder::load_element(simplified, access);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, u16>(
                &raw mut gtest_ar,
                c"IrOpcode::kLoadElement".as_ptr(),
                c"op->opcode()".as_ptr(),
                &IrOpcodeValue::LoadElement,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>>(
                &raw mut gtest_ar,
                c"Operator::kNoDeopt | Operator::kNoThrow | Operator::kNoWrite".as_ptr(),
                c"op->properties()".as_ptr(),
                &bitor::<OperatorProperty, u8>(
                    operator::bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
                    OperatorProperty::NoWrite,
                ),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_6::<ElementAccess>(
                &raw mut gtest_ar,
                c"access".as_ptr(),
                c"ElementAccessOf(op)".as_ptr(),
                access,
                element_access_of(op),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        183,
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
                c"op->ValueInputCount()".as_ptr(),
                &2,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        185,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        186,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        187,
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
                c"4".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &4,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        188,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        190,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        191,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_element_access_operator_test_load_element_test_gtest_registering_dummy() {
    *SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_GTEST_REGISTERING_DUMMY.p() =
        SimplifiedElementAccessOperatorTestLoadElementTest::add_to_registry();
}

impl SimplifiedElementAccessOperatorTestLoadElementTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::destroy(this as *mut SimplifiedElementAccessOperatorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<SimplifiedElementAccessOperatorTest, ElementAccess>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_element_access_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"SimplifiedElementAccessOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            175,
                        );
                        t_2.live()
                    },
                ),
                c"SimplifiedElementAccessOperatorTest".as_ptr(),
                c"LoadElement".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, ElementAccess>>())
                        as *mut TestMetaFactoryVtable<Self, ElementAccess>,
                    TestMetaFactoryVtable::<Self, ElementAccess>::new(),
                ) as *mut TestMetaFactoryBase<ElementAccess>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        175,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::construct(this as *mut SimplifiedElementAccessOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<ElementAccess>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: SimplifiedElementAccessOperatorTestLoadElementTestVtable {
                destroy: SimplifiedElementAccessOperatorTestLoadElementTest::destroy,
                delete: |p0| unsafe {
                    SimplifiedElementAccessOperatorTestLoadElementTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: SimplifiedElementAccessOperatorTestLoadElementTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                SimplifiedElementAccessOperatorTestLoadElementTest,
                base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<ElementAccess> {
                destroy: |p0| unsafe {
                    SimplifiedElementAccessOperatorTestLoadElementTest::destroy((p0 as *mut u8).sub(offset_of!(
                        SimplifiedElementAccessOperatorTestLoadElementTest,
                        base.base_with_param_interface
                    ))
                        as *mut SimplifiedElementAccessOperatorTestLoadElementTest)
                },
                delete: |p0| unsafe {
                    SimplifiedElementAccessOperatorTestLoadElementTest::destroy((p0 as *mut u8).sub(offset_of!(
                        SimplifiedElementAccessOperatorTestLoadElementTest,
                        base.base_with_param_interface
                    ))
                        as *mut SimplifiedElementAccessOperatorTestLoadElementTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        SimplifiedElementAccessOperatorTestLoadElementTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTestStoreElementTest {
    pub base: SimplifiedElementAccessOperatorTest,
}

impl SimplifiedElementAccessOperatorTestStoreElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            simplified =
                SimplifiedOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
        );
        let access = WithParamInterface_2::<ElementAccess>::get_param();
        let op = SimplifiedOperatorBuilder::store_element(simplified, access);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, u16>(
                &raw mut gtest_ar,
                c"IrOpcode::kStoreElement".as_ptr(),
                c"op->opcode()".as_ptr(),
                &IrOpcodeValue::StoreElement,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flags<OperatorProperty, u8>, Flags<OperatorProperty, u8>>(
                &raw mut gtest_ar,
                c"Operator::kNoDeopt | Operator::kNoRead | Operator::kNoThrow".as_ptr(),
                c"op->properties()".as_ptr(),
                &bitor::<OperatorProperty, u8>(
                    operator::bitor(OperatorProperty::NoDeopt, OperatorProperty::NoRead),
                    OperatorProperty::NoThrow,
                ),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_6::<ElementAccess>(
                &raw mut gtest_ar,
                c"access".as_ptr(),
                c"ElementAccessOf(op)".as_ptr(),
                access,
                element_access_of(op),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        204,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        206,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        207,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        208,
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
                c"5".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &5,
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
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
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_simplified_element_access_operator_test_store_element_test_gtest_registering_dummy() {
    *SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_GTEST_REGISTERING_DUMMY.p() =
        SimplifiedElementAccessOperatorTestStoreElementTest::add_to_registry();
}

impl SimplifiedElementAccessOperatorTestStoreElementTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::destroy(this as *mut SimplifiedElementAccessOperatorTest);
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<SimplifiedElementAccessOperatorTest, ElementAccess>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_element_access_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"SimplifiedElementAccessOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            196,
                        );
                        t_2.live()
                    },
                ),
                c"SimplifiedElementAccessOperatorTest".as_ptr(),
                c"StoreElement".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, ElementAccess>>())
                        as *mut TestMetaFactoryVtable<Self, ElementAccess>,
                    TestMetaFactoryVtable::<Self, ElementAccess>::new(),
                ) as *mut TestMetaFactoryBase<ElementAccess>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        196,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::construct(this as *mut SimplifiedElementAccessOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedElementAccessOperatorTestStoreElementTestVtable {
            destroy: SimplifiedElementAccessOperatorTestStoreElementTest::destroy,
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTestStoreElementTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedElementAccessOperatorTestStoreElementTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SimplifiedElementAccessOperatorTestStoreElementTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<ElementAccess> {
            destroy: |p0| unsafe {
                SimplifiedElementAccessOperatorTestStoreElementTest::destroy((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTestStoreElementTest,
                    base.base_with_param_interface
                ))
                    as *mut SimplifiedElementAccessOperatorTestStoreElementTest)
            },
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTestStoreElementTest::destroy((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTestStoreElementTest,
                    base.base_with_param_interface
                ))
                    as *mut SimplifiedElementAccessOperatorTestStoreElementTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTestStoreElementTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<ElementAccess>,
) {
    if always_false() {
        let mut t = rt::room!(tuple<ParamGenerator<ElementAccess>>);
        {
            rt::temp!(t_2, ParamGenerator<ElementAccess>);
            values_in::<ElementAccess, 23>(t_2.p(), ELEMENT_ACCESSES.p());
            make_tuple_param_generator_move::<ElementAccess>(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<ElementAccess>(ret, info);
}

pub unsafe fn gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generator_(
    ret: *mut ParamGenerator<ElementAccess>,
) {
    values_in::<ElementAccess, 23>(ret, ELEMENT_ACCESSES.p());
}

pub static GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_simplified_operator_test_simplified_element_access_operator_test_dummy() {
    *GTEST_SIMPLIFIED_OPERATOR_TEST_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<SimplifiedElementAccessOperatorTest, ElementAccess>::add_test_suite_instantiation(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_simplified_element_access_operator_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
            <basic_string<i8>>::construct_with_s(t.p(), c"SimplifiedElementAccessOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        }, {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 218);
            t_2.live()
        }), {
            <basic_string<i8>>::construct_with_s(t_4.p(), c"SimplifiedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        }, Some(gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generator_), Some(gtest_simplified_operator_test_simplified_element_access_operator_test_eval_generate_name_), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), 218)
    };
}
