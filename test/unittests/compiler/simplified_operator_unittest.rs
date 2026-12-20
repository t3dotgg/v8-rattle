// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-operator-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_make_tuple_T_1148_2ec47, __Cr_tuple_39ed7};
use crate::src::base::flags::{Flags, base_op_and_T_T_19eff, base_op_or_T_T_62dcf};
use crate::src::codegen::machine_type::{MachineType, machine_representation, machine_semantic};
use crate::src::compiler::globals::{kTaggedBase, kUntaggedBase};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{Operator, op_or};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{ElementAccess, ElementAccessOf, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kNoWriteBarrier};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    ValuesIn_ElementAccess_23, ValuesIn_PureOperator_32,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{AlwaysFalse, CodeLocation};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_DefaultParamName_T_384_2e593,
};
use rt::offset_of;

// -----------------------------------------------------------------------------

// Pure operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PureOperator {
    pub constructor: rt::MemberFn,
    pub opcode: IrOpcode_Value,
    pub properties: Flags<u8>,
    pub value_input_count: i32,
}

pub unsafe fn op_shl(os: *mut ostream, pop: *const PureOperator) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, IrOpcode::Mnemonic((*pop).opcode))
}

pub static kPureOperators: rt::Const<[PureOperator; 32]> = rt::Const::new([
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::BooleanNot as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kBooleanNot,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberEqual as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberEqual,
        properties: Flags::<u8, u8> { mask_: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberLessThan as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberLessThan,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberLessThanOrEqual
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberLessThanOrEqual,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberAdd as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberAdd,
        properties: Flags::<u8, u8> { mask_: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberSubtract as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberSubtract,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberMultiply as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberMultiply,
        properties: Flags::<u8, u8> { mask_: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberDivide as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberDivide,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberModulus as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberModulus,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberBitwiseOr as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberBitwiseOr,
        properties: Flags::<u8, u8> { mask_: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberBitwiseXor as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberBitwiseXor,
        properties: Flags::<u8, u8> { mask_: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberBitwiseAnd as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberBitwiseAnd,
        properties: Flags::<u8, u8> { mask_: 125, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberShiftLeft as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberShiftLeft,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberShiftRight as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberShiftRight,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberShiftRightLogical
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberShiftRightLogical,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 2,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberToInt32 as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberToInt32,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::NumberToUint32 as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kNumberToUint32,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeTaggedSignedToInt32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeTaggedSignedToInt32,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeTaggedToInt32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeTaggedToInt32,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeTaggedToUint32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeTaggedToUint32,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeTaggedToFloat64
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeTaggedToFloat64,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeInt32ToTagged
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeInt32ToTagged,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeUint32ToTagged
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeUint32ToTagged,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeTaggedToBit
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeTaggedToBit,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ChangeBitToTagged
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kChangeBitToTagged,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::TruncateNumberOrOddballToWord32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kTruncateNumberOrOddballToWord32,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::TruncateNumberOrOddballOrHoleToWord32
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kTruncateNumberOrOddballOrHoleToWord32,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::TruncateTaggedToFloat64
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kTruncateTaggedToFloat64,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::TruncateTaggedToBit
                as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kTruncateTaggedToBit,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ObjectIsNumber as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kObjectIsNumber,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ObjectIsReceiver as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kObjectIsReceiver,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            SimplifiedOperatorBuilder::ObjectIsSmi as unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kObjectIsSmi,
        properties: Flags::<u8, u8> { mask_: 124, _of: std::marker::PhantomData },
        value_input_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest {
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_WithParamInterface_PureOperator: WithParamInterface<PureOperator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_vtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub SetUp: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub TearDown: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub TestBody: unsafe fn(*mut SimplifiedPureOperatorTest),
    pub Setup: unsafe fn(*mut SimplifiedPureOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedPureOperatorTest_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTest_vtable>,
    rt::VTable<WithParamInterface_vtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTest_vtable {
            destroy: SimplifiedPureOperatorTest::dtor,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SimplifiedPureOperatorTest, base_WithParamInterface_PureOperator) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedPureOperatorTest, base_WithParamInterface_PureOperator))
                        as *mut SimplifiedPureOperatorTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedPureOperatorTest, base_WithParamInterface_PureOperator))
                        as *mut SimplifiedPureOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SimplifiedPureOperatorTest, base_WithParamInterface_PureOperator))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedPureOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        (*this).base_WithParamInterface_PureOperator = WithParamInterface::<PureOperator>::testing_new_41b53();
        *(this as *mut *const rt::Table) = &raw const SimplifiedPureOperatorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_PureOperator.vptr =
            &raw const SimplifiedPureOperatorTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<PureOperator>::testing_dtor_fb2c8(&raw mut (*this).base_WithParamInterface_PureOperator);
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test {
    pub base: SimplifiedPureOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test),
    pub SetUp: unsafe fn(*mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test),
    pub TearDown: unsafe fn(*mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test),
    pub TestBody: unsafe fn(*mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_vtable {
            destroy: SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test::dtor,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test,
            base.base_WithParamInterface_PureOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test)
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_PureOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::AddTestPattern_TestMetaFactoryBase_PureOperator_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SimplifiedPureOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedPureOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 81);
                t_2.live()
            }), c"SimplifiedPureOperatorTest".as_ptr(), c"InstancesAreGloballyShared".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>()) as *mut TestMetaFactory<Self, PureOperator>, TestMetaFactory::<Self, PureOperator>::internal_new_6a71a()) as *mut TestMetaFactoryBase<PureOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 81);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedPureOperatorTest::ctor(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_PureOperator.vptr =
            &raw const SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let pop = WithParamInterface::<PureOperator>::testing_GetParam_388ec();
        rt::local!(simplified1, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(simplified2, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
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
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_() {
    *SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_.p() =
        SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test::AddToRegistry();
}

impl SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimplifiedPureOperatorTest::dtor(this as *mut SimplifiedPureOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test {
    pub base: SimplifiedPureOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test),
    pub SetUp: unsafe fn(*mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TearDown: unsafe fn(*mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TestBody: unsafe fn(*mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
            destroy: SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test::dtor,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test,
            base.base_WithParamInterface_PureOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test)
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_PureOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::AddTestPattern_TestMetaFactoryBase_PureOperator_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SimplifiedPureOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedPureOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 89);
                t_2.live()
            }), c"SimplifiedPureOperatorTest".as_ptr(), c"NumberOfInputsAndOutputs".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>()) as *mut TestMetaFactory<Self, PureOperator>, TestMetaFactory::<Self, PureOperator>::internal_new_22966()) as *mut TestMetaFactoryBase<PureOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 89);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedPureOperatorTest::ctor(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_PureOperator.vptr =
            &raw const SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(simplified, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let pop = WithParamInterface::<PureOperator>::testing_GetParam_388ec();
        let op: *const Operator =
            (*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
                (*pop).constructor.adjust(simplified),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"pop.value_input_count".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &raw const (*pop).value_input_count,
                &Operator::ValueInputCount(op),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &0,
                &Operator::EffectInputCount(op),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &0,
                &Operator::ControlInputCount(op),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"pop.value_input_count".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &raw const (*pop).value_input_count,
                &OperatorProperties::GetTotalInputCount(op),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &1,
                &Operator::ValueOutputCount(op),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &0,
                &Operator::EffectOutputCount(op),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::ControlOutputCount(op),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_() {
    *SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_.p() =
        SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test::AddToRegistry();
}

impl SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimplifiedPureOperatorTest::dtor(this as *mut SimplifiedPureOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_OpcodeIsCorrect_Test {
    pub base: SimplifiedPureOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test),
    pub SetUp: unsafe fn(*mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test),
    pub TearDown: unsafe fn(*mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test),
    pub TestBody: unsafe fn(*mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test),
    pub Setup:
        unsafe fn(*mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_vtable {
            destroy: SimplifiedPureOperatorTest_OpcodeIsCorrect_Test::dtor,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_OpcodeIsCorrect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimplifiedPureOperatorTest_OpcodeIsCorrect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedPureOperatorTest_OpcodeIsCorrect_Test,
            base.base_WithParamInterface_PureOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test)
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_OpcodeIsCorrect_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_PureOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedPureOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::AddTestPattern_TestMetaFactoryBase_PureOperator_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SimplifiedPureOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedPureOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 105);
                t_2.live()
            }), c"SimplifiedPureOperatorTest".as_ptr(), c"OpcodeIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>()) as *mut TestMetaFactory<Self, PureOperator>, TestMetaFactory::<Self, PureOperator>::internal_new_25ccb()) as *mut TestMetaFactoryBase<PureOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 105);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedPureOperatorTest::ctor(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_PureOperator.vptr =
            &raw const SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(simplified, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let pop = WithParamInterface::<PureOperator>::testing_GetParam_388ec();
        let op: *const Operator =
            (*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
                (*pop).constructor.adjust(simplified),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_u16(
                &raw mut gtest_ar,
                c"pop.opcode".as_ptr(),
                c"op->opcode()".as_ptr(),
                &raw const (*pop).opcode,
                &Operator::opcode(op),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_() {
    *SimplifiedPureOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_.p() =
        SimplifiedPureOperatorTest_OpcodeIsCorrect_Test::AddToRegistry();
}

impl SimplifiedPureOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimplifiedPureOperatorTest::dtor(this as *mut SimplifiedPureOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_Properties_Test {
    pub base: SimplifiedPureOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedPureOperatorTest_Properties_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedPureOperatorTest_Properties_Test),
    pub delete: unsafe fn(*mut SimplifiedPureOperatorTest_Properties_Test),
    pub SetUp: unsafe fn(*mut SimplifiedPureOperatorTest_Properties_Test),
    pub TearDown: unsafe fn(*mut SimplifiedPureOperatorTest_Properties_Test),
    pub TestBody: unsafe fn(*mut SimplifiedPureOperatorTest_Properties_Test),
    pub Setup: unsafe fn(*mut SimplifiedPureOperatorTest_Properties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedPureOperatorTest_Properties_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedPureOperatorTest_Properties_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<PureOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedPureOperatorTest_Properties_Test_vtable {
            destroy: SimplifiedPureOperatorTest_Properties_Test::dtor,
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_Properties_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimplifiedPureOperatorTest_Properties_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedPureOperatorTest_Properties_Test,
            base.base_WithParamInterface_PureOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<PureOperator> {
            destroy: |p0| unsafe {
                SimplifiedPureOperatorTest_Properties_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_Properties_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_Properties_Test)
            },
            delete: |p0| unsafe {
                SimplifiedPureOperatorTest_Properties_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_Properties_Test,
                    base.base_WithParamInterface_PureOperator
                ))
                    as *mut SimplifiedPureOperatorTest_Properties_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedPureOperatorTest_Properties_Test,
                    base.base_WithParamInterface_PureOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedPureOperatorTest_Properties_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::AddTestPattern_TestMetaFactoryBase_PureOperator_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SimplifiedPureOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedPureOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 113);
                t_2.live()
            }), c"SimplifiedPureOperatorTest".as_ptr(), c"Properties".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, PureOperator>>()) as *mut TestMetaFactory<Self, PureOperator>, TestMetaFactory::<Self, PureOperator>::internal_new_63e33()) as *mut TestMetaFactoryBase<PureOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 113);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedPureOperatorTest::ctor(this as *mut SimplifiedPureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedPureOperatorTest_Properties_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_PureOperator.vptr =
            &raw const SimplifiedPureOperatorTest_Properties_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(simplified, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let pop = WithParamInterface::<PureOperator>::testing_GetParam_388ec();
        let op: *const Operator =
            (*pop).constructor.get::<unsafe fn(*mut SimplifiedOperatorBuilder) -> *const Operator, _>(simplified)(
                (*pop).constructor.adjust(simplified),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_a4d6(
                &raw mut gtest_ar,
                c"pop.properties".as_ptr(),
                c"op->properties() & pop.properties".as_ptr(),
                &raw const (*pop).properties,
                &base_op_and_T_T_19eff(Operator::properties(op), (*pop).properties),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SimplifiedPureOperatorTest_Properties_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_SimplifiedPureOperatorTest_Properties_Test_gtest_registering_dummy_() {
    *SimplifiedPureOperatorTest_Properties_Test_gtest_registering_dummy_.p() =
        SimplifiedPureOperatorTest_Properties_Test::AddToRegistry();
}

impl SimplifiedPureOperatorTest_Properties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SimplifiedPureOperatorTest::dtor(this as *mut SimplifiedPureOperatorTest); }
}

pub unsafe fn gtest_SimplifiedOperatorTestSimplifiedPureOperatorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<PureOperator>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<PureOperator>>);
        {
            rt::temp!(t_1, ParamGenerator<PureOperator>);
            ValuesIn_PureOperator_32(t_1.p(), kPureOperators.p());
            __Cr_make_tuple_T_1148_2ec47::<PureOperator>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<PureOperator>(ret, info);
}

pub unsafe fn gtest_SimplifiedOperatorTestSimplifiedPureOperatorTest_EvalGenerator_(
    ret: *mut ParamGenerator<PureOperator>,
) {
    ValuesIn_PureOperator_32(ret, kPureOperators.p());
}

pub static gtest_SimplifiedOperatorTestSimplifiedPureOperatorTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_SimplifiedOperatorTestSimplifiedPureOperatorTest_dummy_() {
    *gtest_SimplifiedOperatorTestSimplifiedPureOperatorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SimplifiedPureOperatorTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"SimplifiedPureOperatorTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                <basic_string<i8>>::ctor_0(t_4.p(), c"SimplifiedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_SimplifiedOperatorTestSimplifiedPureOperatorTest_EvalGenerator_),
            Some(gtest_SimplifiedOperatorTestSimplifiedPureOperatorTest_EvalGenerateName_),
            c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
            121,
        )
    };
}

// -----------------------------------------------------------------------------

// Element access operators.

pub static kElementAccesses: rt::Late<[ElementAccess; 23]> = rt::Late::zeroed();

pub unsafe fn start_kElementAccesses() {
    *kElementAccesses.start() = [
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            FixedArray::OffsetOfDataStart_FixedArray(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Any(), MachineType::Int8(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Any(), MachineType::Int16(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Any(), MachineType::Int32(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Any(), MachineType::Uint8(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Any(), MachineType::Uint16(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Any(), MachineType::Uint32(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Signed32(), MachineType::Int8(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Unsigned32(), MachineType::Uint8(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Signed32(), MachineType::Int16(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Unsigned32(), MachineType::Uint16(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Signed32(), MachineType::Int32(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(kUntaggedBase, 0, Type::Unsigned32(), MachineType::Uint32(), kNoWriteBarrier),
        ElementAccess::new_BaseTaggedness(
            kUntaggedBase,
            0,
            Type::Number(),
            MachineType::new_MachineRepresentation(machine_representation::kFloat32, machine_semantic::kNone),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kUntaggedBase,
            0,
            Type::Number(),
            MachineType::new_MachineRepresentation(machine_representation::kFloat64, machine_semantic::kNone),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Signed32(),
            MachineType::Int8(),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Unsigned32(),
            MachineType::Uint8(),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Signed32(),
            MachineType::Int16(),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Unsigned32(),
            MachineType::Uint16(),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Signed32(),
            MachineType::Int32(),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Unsigned32(),
            MachineType::Uint32(),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Number(),
            MachineType::new_MachineRepresentation(machine_representation::kFloat32, machine_semantic::kNone),
            kNoWriteBarrier,
        ),
        ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            ByteArray::OffsetOfDataStart_ByteArray(),
            Type::Number(),
            MachineType::new_MachineRepresentation(machine_representation::kFloat32, machine_semantic::kNone),
            kNoWriteBarrier,
        ),
    ];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest {
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_WithParamInterface_ElementAccess: WithParamInterface<ElementAccess>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest_vtable {
    pub destroy: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub delete: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub SetUp: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub TearDown: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub TestBody: unsafe fn(*mut SimplifiedElementAccessOperatorTest),
    pub Setup: unsafe fn(*mut SimplifiedElementAccessOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedElementAccessOperatorTest_VTABLE: rt::Const<(
    rt::VTable<SimplifiedElementAccessOperatorTest_vtable>,
    rt::VTable<WithParamInterface_vtable<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedElementAccessOperatorTest_vtable {
            destroy: SimplifiedElementAccessOperatorTest::dtor,
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SimplifiedElementAccessOperatorTest, base_WithParamInterface_ElementAccess)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<ElementAccess> {
            destroy: |p0| unsafe {
                SimplifiedElementAccessOperatorTest::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedElementAccessOperatorTest, base_WithParamInterface_ElementAccess))
                        as *mut SimplifiedElementAccessOperatorTest,
                )
            },
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedElementAccessOperatorTest, base_WithParamInterface_ElementAccess))
                        as *mut SimplifiedElementAccessOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(SimplifiedElementAccessOperatorTest, base_WithParamInterface_ElementAccess))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedElementAccessOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        (*this).base_WithParamInterface_ElementAccess = WithParamInterface::<ElementAccess>::testing_new_71ff4();
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedElementAccessOperatorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_ElementAccess.vptr =
            &raw const SimplifiedElementAccessOperatorTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<ElementAccess>::testing_dtor_57210(&raw mut (*this).base_WithParamInterface_ElementAccess);
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest_LoadElement_Test {
    pub base: SimplifiedElementAccessOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest_LoadElement_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedElementAccessOperatorTest_LoadElement_Test),
    pub delete: unsafe fn(*mut SimplifiedElementAccessOperatorTest_LoadElement_Test),
    pub SetUp: unsafe fn(*mut SimplifiedElementAccessOperatorTest_LoadElement_Test),
    pub TearDown: unsafe fn(*mut SimplifiedElementAccessOperatorTest_LoadElement_Test),
    pub TestBody: unsafe fn(*mut SimplifiedElementAccessOperatorTest_LoadElement_Test),
    pub Setup:
        unsafe fn(*mut SimplifiedElementAccessOperatorTest_LoadElement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedElementAccessOperatorTest_LoadElement_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedElementAccessOperatorTest_LoadElement_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedElementAccessOperatorTest_LoadElement_Test_vtable {
            destroy: SimplifiedElementAccessOperatorTest_LoadElement_Test::dtor,
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest_LoadElement_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimplifiedElementAccessOperatorTest_LoadElement_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedElementAccessOperatorTest_LoadElement_Test,
            base.base_WithParamInterface_ElementAccess
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<ElementAccess> {
            destroy: |p0| unsafe {
                SimplifiedElementAccessOperatorTest_LoadElement_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTest_LoadElement_Test,
                    base.base_WithParamInterface_ElementAccess
                ))
                    as *mut SimplifiedElementAccessOperatorTest_LoadElement_Test)
            },
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest_LoadElement_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTest_LoadElement_Test,
                    base.base_WithParamInterface_ElementAccess
                ))
                    as *mut SimplifiedElementAccessOperatorTest_LoadElement_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTest_LoadElement_Test,
                    base.base_WithParamInterface_ElementAccess
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedElementAccessOperatorTest_LoadElement_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SimplifiedElementAccessOperatorTest, ElementAccess>::AddTestPattern_TestMetaFactoryBase_ElementAccess_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_7c90(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedElementAccessOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 175);
                t_2.live()
            }), c"SimplifiedElementAccessOperatorTest".as_ptr(), c"LoadElement".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, ElementAccess>>()) as *mut TestMetaFactory<Self, ElementAccess>, TestMetaFactory::<Self, ElementAccess>::internal_new_fc436()) as *mut TestMetaFactoryBase<ElementAccess>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 175);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::ctor(this as *mut SimplifiedElementAccessOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedElementAccessOperatorTest_LoadElement_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_ElementAccess.vptr =
            &raw const SimplifiedElementAccessOperatorTest_LoadElement_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(simplified, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let access = WithParamInterface::<ElementAccess>::testing_GetParam_f18ec();
        let op = SimplifiedOperatorBuilder::LoadElement(simplified, access);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_u16(
                &raw mut gtest_ar,
                c"IrOpcode::kLoadElement".as_ptr(),
                c"op->opcode()".as_ptr(),
                &IrOpcode::kLoadElement,
                &Operator::opcode(op),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_a4d6(
                &raw mut gtest_ar,
                c"Operator::kNoDeopt | Operator::kNoThrow | Operator::kNoWrite".as_ptr(),
                c"op->properties()".as_ptr(),
                &base_op_or_T_T_62dcf(op_or(Operator::kNoDeopt, Operator::kNoThrow), Operator::kNoWrite),
                &Operator::properties(op),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ElementAccess_ElementAccess(
                &raw mut gtest_ar,
                c"access".as_ptr(),
                c"ElementAccessOf(op)".as_ptr(),
                access,
                ElementAccessOf(op),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &2,
                &Operator::ValueInputCount(op),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
                &Operator::EffectInputCount(op),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &1,
                &Operator::ControlInputCount(op),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &4,
                &OperatorProperties::GetTotalInputCount(op),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &1,
                &Operator::ValueOutputCount(op),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &1,
                &Operator::EffectOutputCount(op),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::ControlOutputCount(op),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static SimplifiedElementAccessOperatorTest_LoadElement_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_SimplifiedElementAccessOperatorTest_LoadElement_Test_gtest_registering_dummy_() {
    *SimplifiedElementAccessOperatorTest_LoadElement_Test_gtest_registering_dummy_.p() =
        SimplifiedElementAccessOperatorTest_LoadElement_Test::AddToRegistry();
}

impl SimplifiedElementAccessOperatorTest_LoadElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::dtor(this as *mut SimplifiedElementAccessOperatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest_StoreElement_Test {
    pub base: SimplifiedElementAccessOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedElementAccessOperatorTest_StoreElement_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedElementAccessOperatorTest_StoreElement_Test),
    pub delete: unsafe fn(*mut SimplifiedElementAccessOperatorTest_StoreElement_Test),
    pub SetUp: unsafe fn(*mut SimplifiedElementAccessOperatorTest_StoreElement_Test),
    pub TearDown: unsafe fn(*mut SimplifiedElementAccessOperatorTest_StoreElement_Test),
    pub TestBody: unsafe fn(*mut SimplifiedElementAccessOperatorTest_StoreElement_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedElementAccessOperatorTest_StoreElement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedElementAccessOperatorTest_StoreElement_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedElementAccessOperatorTest_StoreElement_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<ElementAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedElementAccessOperatorTest_StoreElement_Test_vtable {
            destroy: SimplifiedElementAccessOperatorTest_StoreElement_Test::dtor,
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest_StoreElement_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SimplifiedElementAccessOperatorTest_StoreElement_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SimplifiedElementAccessOperatorTest_StoreElement_Test,
            base.base_WithParamInterface_ElementAccess
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<ElementAccess> {
            destroy: |p0| unsafe {
                SimplifiedElementAccessOperatorTest_StoreElement_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTest_StoreElement_Test,
                    base.base_WithParamInterface_ElementAccess
                ))
                    as *mut SimplifiedElementAccessOperatorTest_StoreElement_Test)
            },
            delete: |p0| unsafe {
                SimplifiedElementAccessOperatorTest_StoreElement_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTest_StoreElement_Test,
                    base.base_WithParamInterface_ElementAccess
                ))
                    as *mut SimplifiedElementAccessOperatorTest_StoreElement_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SimplifiedElementAccessOperatorTest_StoreElement_Test,
                    base.base_WithParamInterface_ElementAccess
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SimplifiedElementAccessOperatorTest_StoreElement_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SimplifiedElementAccessOperatorTest, ElementAccess>::AddTestPattern_TestMetaFactoryBase_ElementAccess_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_7c90(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedElementAccessOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 196);
                t_2.live()
            }), c"SimplifiedElementAccessOperatorTest".as_ptr(), c"StoreElement".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, ElementAccess>>()) as *mut TestMetaFactory<Self, ElementAccess>, TestMetaFactory::<Self, ElementAccess>::internal_new_f1245()) as *mut TestMetaFactoryBase<ElementAccess>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 196);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::ctor(this as *mut SimplifiedElementAccessOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedElementAccessOperatorTest_StoreElement_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_ElementAccess.vptr =
            &raw const SimplifiedElementAccessOperatorTest_StoreElement_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(simplified, SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            simplified,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let access = WithParamInterface::<ElementAccess>::testing_GetParam_f18ec();
        let op = SimplifiedOperatorBuilder::StoreElement(simplified, access);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_u16(
                &raw mut gtest_ar,
                c"IrOpcode::kStoreElement".as_ptr(),
                c"op->opcode()".as_ptr(),
                &IrOpcode::kStoreElement,
                &Operator::opcode(op),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_a4d6(
                &raw mut gtest_ar,
                c"Operator::kNoDeopt | Operator::kNoRead | Operator::kNoThrow".as_ptr(),
                c"op->properties()".as_ptr(),
                &base_op_or_T_T_62dcf(op_or(Operator::kNoDeopt, Operator::kNoRead), Operator::kNoThrow),
                &Operator::properties(op),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ElementAccess_ElementAccess(
                &raw mut gtest_ar,
                c"access".as_ptr(),
                c"ElementAccessOf(op)".as_ptr(),
                access,
                ElementAccessOf(op),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &3,
                &Operator::ValueInputCount(op),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
                &Operator::EffectInputCount(op),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &1,
                &Operator::ControlInputCount(op),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &5,
                &OperatorProperties::GetTotalInputCount(op),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &0,
                &Operator::ValueOutputCount(op),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &1,
                &Operator::EffectOutputCount(op),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::ControlOutputCount(op),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static SimplifiedElementAccessOperatorTest_StoreElement_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_SimplifiedElementAccessOperatorTest_StoreElement_Test_gtest_registering_dummy_() {
    *SimplifiedElementAccessOperatorTest_StoreElement_Test_gtest_registering_dummy_.p() =
        SimplifiedElementAccessOperatorTest_StoreElement_Test::AddToRegistry();
}

impl SimplifiedElementAccessOperatorTest_StoreElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedElementAccessOperatorTest::dtor(this as *mut SimplifiedElementAccessOperatorTest);
    }
}

pub unsafe fn gtest_SimplifiedOperatorTestSimplifiedElementAccessOperatorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<ElementAccess>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<ElementAccess>>);
        {
            rt::temp!(t_1, ParamGenerator<ElementAccess>);
            ValuesIn_ElementAccess_23(t_1.p(), kElementAccesses.p());
            __Cr_make_tuple_T_1148_2ec47::<ElementAccess>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<ElementAccess>(ret, info);
}

pub unsafe fn gtest_SimplifiedOperatorTestSimplifiedElementAccessOperatorTest_EvalGenerator_(
    ret: *mut ParamGenerator<ElementAccess>,
) {
    ValuesIn_ElementAccess_23(ret, kElementAccesses.p());
}

pub static gtest_SimplifiedOperatorTestSimplifiedElementAccessOperatorTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_SimplifiedOperatorTestSimplifiedElementAccessOperatorTest_dummy_() {
    *gtest_SimplifiedOperatorTestSimplifiedElementAccessOperatorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<SimplifiedElementAccessOperatorTest, ElementAccess>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_7c90(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"SimplifiedElementAccessOperatorTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        218,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"SimplifiedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_SimplifiedOperatorTestSimplifiedElementAccessOperatorTest_EvalGenerator_),
            Some(gtest_SimplifiedOperatorTestSimplifiedElementAccessOperatorTest_EvalGenerateName_),
            c"../../test/unittests/compiler/simplified-operator-unittest.cc".as_ptr(),
            218,
        )
    };
}
