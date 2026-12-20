// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-operator-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_make_tuple_T_1148_2ec47, __Cr_tuple_39ed7};
use crate::src::base::flags::Flags;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::ValuesIn_SharedOperator_5;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{AlwaysFalse, CodeLocation};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_DefaultParamName_T_384_2e593,
};
use rt::offset_of;

// -----------------------------------------------------------------------------
// Shared operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOperator {
    pub constructor: rt::MemberFn,
    pub opcode: IrOpcode_Value,
    pub properties: Flags<u8>,
    pub value_input_count: i32,
    pub frame_state_input_count: i32,
    pub effect_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
    pub effect_output_count: i32,
    pub control_output_count: i32,
}

pub static kSharedOperators: rt::Const<[SharedOperator; 5]> = rt::Const::new([
    SharedOperator {
        constructor: rt::MemberFn::new(
            JSOperatorBuilder::ToNumber as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kJSToNumber,
        properties: Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData },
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
            JSOperatorBuilder::ToString as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kJSToString,
        properties: Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData },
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
            JSOperatorBuilder::ToName as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kJSToName,
        properties: Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData },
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
            JSOperatorBuilder::ToObject as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kJSToObject,
        properties: Flags::<u8, u8> { mask_: Operator::kFoldable, _of: std::marker::PhantomData },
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
            JSOperatorBuilder::Create as unsafe fn(*mut JSOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kJSCreate,
        properties: Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData },
        value_input_count: 2,
        frame_state_input_count: 1,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 2,
    },
]);

pub unsafe fn op_shl(os: *mut ostream, sop: *const SharedOperator) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, IrOpcode::Mnemonic((*sop).opcode))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest {
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_WithParamInterface_SharedOperator: WithParamInterface<SharedOperator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_vtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTest),
    pub delete: unsafe fn(*mut JSSharedOperatorTest),
    pub SetUp: unsafe fn(*mut JSSharedOperatorTest),
    pub TearDown: unsafe fn(*mut JSSharedOperatorTest),
    pub TestBody: unsafe fn(*mut JSSharedOperatorTest),
    pub Setup: unsafe fn(*mut JSSharedOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSSharedOperatorTest_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTest_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSSharedOperatorTest_vtable {
            destroy: JSSharedOperatorTest::dtor,
            delete: |p0| unsafe {
                JSSharedOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(JSSharedOperatorTest, base_WithParamInterface_SharedOperator) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                JSSharedOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTest, base_WithParamInterface_SharedOperator))
                        as *mut JSSharedOperatorTest,
                )
            },
            delete: |p0| unsafe {
                JSSharedOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTest, base_WithParamInterface_SharedOperator))
                        as *mut JSSharedOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(JSSharedOperatorTest, base_WithParamInterface_SharedOperator))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl JSSharedOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        (*this).base_WithParamInterface_SharedOperator = WithParamInterface::<SharedOperator>::testing_new_5cde6();
        *(this as *mut *const rt::Table) = &raw const JSSharedOperatorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_SharedOperator.vptr =
            &raw const JSSharedOperatorTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<SharedOperator>::testing_dtor_4febb(
            &raw mut (*this).base_WithParamInterface_SharedOperator,
        );
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_InstancesAreGloballyShared_Test {
    pub base: JSSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_InstancesAreGloballyShared_Test_vtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub delete: unsafe fn(*mut JSSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub SetUp: unsafe fn(*mut JSSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub TearDown: unsafe fn(*mut JSSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub TestBody: unsafe fn(*mut JSSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub Setup:
        unsafe fn(*mut JSSharedOperatorTest_InstancesAreGloballyShared_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSSharedOperatorTest_InstancesAreGloballyShared_Test_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTest_InstancesAreGloballyShared_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSSharedOperatorTest_InstancesAreGloballyShared_Test_vtable {
            destroy: JSSharedOperatorTest_InstancesAreGloballyShared_Test::dtor,
            delete: |p0| unsafe {
                JSSharedOperatorTest_InstancesAreGloballyShared_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JSSharedOperatorTest_InstancesAreGloballyShared_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            JSSharedOperatorTest_InstancesAreGloballyShared_Test,
            base.base_WithParamInterface_SharedOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                JSSharedOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut JSSharedOperatorTest_InstancesAreGloballyShared_Test)
            },
            delete: |p0| unsafe {
                JSSharedOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut JSSharedOperatorTest_InstancesAreGloballyShared_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_SharedOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl JSSharedOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<JSSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_62504(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_JSSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"JSSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 62);
                t_2.live()
            }), c"JSSharedOperatorTest".as_ptr(), c"InstancesAreGloballyShared".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_a9dc9()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 62);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSSharedOperatorTest::ctor(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JSSharedOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const JSSharedOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_03f1b();
        rt::local!(javascript1, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(javascript2, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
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
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static JSSharedOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_JSSharedOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_() {
    *JSSharedOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_.p() =
        JSSharedOperatorTest_InstancesAreGloballyShared_Test::AddToRegistry();
}

impl JSSharedOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSSharedOperatorTest::dtor(this as *mut JSSharedOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_NumberOfInputsAndOutputs_Test {
    pub base: JSSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub delete: unsafe fn(*mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub SetUp: unsafe fn(*mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TearDown: unsafe fn(*mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TestBody: unsafe fn(*mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub Setup:
        unsafe fn(*mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
            destroy: JSSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor,
            delete: |p0| unsafe {
                JSSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JSSharedOperatorTest_NumberOfInputsAndOutputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            JSSharedOperatorTest_NumberOfInputsAndOutputs_Test,
            base.base_WithParamInterface_SharedOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                JSSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test)
            },
            delete: |p0| unsafe {
                JSSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut JSSharedOperatorTest_NumberOfInputsAndOutputs_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_SharedOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl JSSharedOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<JSSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_62504(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_JSSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"JSSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 70);
                t_2.live()
            }), c"JSSharedOperatorTest".as_ptr(), c"NumberOfInputsAndOutputs".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_bcdd6()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 70);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSSharedOperatorTest::ctor(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(javascript, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_03f1b();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
                (*sop).constructor.adjust(javascript),
            );
        let context_input_count: i32 = 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"sop.value_input_count".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &raw const (*sop).value_input_count,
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        76,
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
                c"context_input_count".as_ptr(),
                c"OperatorProperties::GetContextInputCount(op)".as_ptr(),
                &raw const context_input_count,
                &OperatorProperties::GetContextInputCount(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        77,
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
                c"sop.frame_state_input_count".as_ptr(),
                c"OperatorProperties::GetFrameStateInputCount(op)".as_ptr(),
                &raw const (*sop).frame_state_input_count,
                &OperatorProperties::GetFrameStateInputCount(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        79,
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
                c"sop.effect_input_count".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &raw const (*sop).effect_input_count,
                &Operator::EffectInputCount(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        80,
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
                c"sop.control_input_count".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &raw const (*sop).control_input_count,
                &Operator::ControlInputCount(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"sop.value_input_count + context_input_count + sop.frame_state_input_count + sop.effect_input_count + sop.control_input_count".as_ptr(), c"OperatorProperties::GetTotalInputCount(op)".as_ptr(), &(*sop).value_input_count.wrapping_add(context_input_count).wrapping_add((*sop).frame_state_input_count).wrapping_add((*sop).effect_input_count).wrapping_add((*sop).control_input_count), &OperatorProperties::GetTotalInputCount(op));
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        85,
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
                c"sop.value_output_count".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &raw const (*sop).value_output_count,
                &Operator::ValueOutputCount(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        87,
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
                c"sop.effect_output_count".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &raw const (*sop).effect_output_count,
                &Operator::EffectOutputCount(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        88,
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
                c"sop.control_output_count".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &raw const (*sop).control_output_count,
                &Operator::ControlOutputCount(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_() {
    *JSSharedOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_.p() =
        JSSharedOperatorTest_NumberOfInputsAndOutputs_Test::AddToRegistry();
}

impl JSSharedOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSSharedOperatorTest::dtor(this as *mut JSSharedOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_OpcodeIsCorrect_Test {
    pub base: JSSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_OpcodeIsCorrect_Test_vtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTest_OpcodeIsCorrect_Test),
    pub delete: unsafe fn(*mut JSSharedOperatorTest_OpcodeIsCorrect_Test),
    pub SetUp: unsafe fn(*mut JSSharedOperatorTest_OpcodeIsCorrect_Test),
    pub TearDown: unsafe fn(*mut JSSharedOperatorTest_OpcodeIsCorrect_Test),
    pub TestBody: unsafe fn(*mut JSSharedOperatorTest_OpcodeIsCorrect_Test),
    pub Setup: unsafe fn(*mut JSSharedOperatorTest_OpcodeIsCorrect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSSharedOperatorTest_OpcodeIsCorrect_Test_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTest_OpcodeIsCorrect_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSSharedOperatorTest_OpcodeIsCorrect_Test_vtable {
            destroy: JSSharedOperatorTest_OpcodeIsCorrect_Test::dtor,
            delete: |p0| unsafe {
                JSSharedOperatorTest_OpcodeIsCorrect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JSSharedOperatorTest_OpcodeIsCorrect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            JSSharedOperatorTest_OpcodeIsCorrect_Test,
            base.base_WithParamInterface_SharedOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                JSSharedOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut JSSharedOperatorTest_OpcodeIsCorrect_Test)
            },
            delete: |p0| unsafe {
                JSSharedOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut JSSharedOperatorTest_OpcodeIsCorrect_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    JSSharedOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_SharedOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl JSSharedOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<JSSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_62504(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_JSSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"JSSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 93);
                t_2.live()
            }), c"JSSharedOperatorTest".as_ptr(), c"OpcodeIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_0e53a()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 93);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSSharedOperatorTest::ctor(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JSSharedOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const JSSharedOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(javascript, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_03f1b();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
                (*sop).constructor.adjust(javascript),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_u16(
                &raw mut gtest_ar,
                c"sop.opcode".as_ptr(),
                c"op->opcode()".as_ptr(),
                &raw const (*sop).opcode,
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static JSSharedOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_JSSharedOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_() {
    *JSSharedOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_.p() =
        JSSharedOperatorTest_OpcodeIsCorrect_Test::AddToRegistry();
}

impl JSSharedOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSSharedOperatorTest::dtor(this as *mut JSSharedOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_Properties_Test {
    pub base: JSSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSharedOperatorTest_Properties_Test_vtable {
    pub destroy: unsafe fn(*mut JSSharedOperatorTest_Properties_Test),
    pub delete: unsafe fn(*mut JSSharedOperatorTest_Properties_Test),
    pub SetUp: unsafe fn(*mut JSSharedOperatorTest_Properties_Test),
    pub TearDown: unsafe fn(*mut JSSharedOperatorTest_Properties_Test),
    pub TestBody: unsafe fn(*mut JSSharedOperatorTest_Properties_Test),
    pub Setup: unsafe fn(*mut JSSharedOperatorTest_Properties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSSharedOperatorTest_Properties_Test_VTABLE: rt::Const<(
    rt::VTable<JSSharedOperatorTest_Properties_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: JSSharedOperatorTest_Properties_Test_vtable {
                destroy: JSSharedOperatorTest_Properties_Test::dtor,
                delete: |p0| unsafe {
                    JSSharedOperatorTest_Properties_Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                TestBody: JSSharedOperatorTest_Properties_Test::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                JSSharedOperatorTest_Properties_Test,
                base.base_WithParamInterface_SharedOperator
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface_vtable::<SharedOperator> {
                destroy: |p0| unsafe {
                    JSSharedOperatorTest_Properties_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTest_Properties_Test,
                        base.base_WithParamInterface_SharedOperator
                    ))
                        as *mut JSSharedOperatorTest_Properties_Test)
                },
                delete: |p0| unsafe {
                    JSSharedOperatorTest_Properties_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTest_Properties_Test,
                        base.base_WithParamInterface_SharedOperator
                    ))
                        as *mut JSSharedOperatorTest_Properties_Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        JSSharedOperatorTest_Properties_Test,
                        base.base_WithParamInterface_SharedOperator
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

impl JSSharedOperatorTest_Properties_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<JSSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_62504(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_JSSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"JSSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 101);
                t_2.live()
            }), c"JSSharedOperatorTest".as_ptr(), c"Properties".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_72485()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 101);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSSharedOperatorTest::ctor(this as *mut JSSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const JSSharedOperatorTest_Properties_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const JSSharedOperatorTest_Properties_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(javascript, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_03f1b();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut JSOperatorBuilder) -> *const Operator, _>(javascript)(
                (*sop).constructor.adjust(javascript),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_a4d6(
                &raw mut gtest_ar,
                c"sop.properties".as_ptr(),
                c"op->properties()".as_ptr(),
                &raw const (*sop).properties,
                &Operator::properties(op),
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
                        c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static JSSharedOperatorTest_Properties_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_JSSharedOperatorTest_Properties_Test_gtest_registering_dummy_() {
    *JSSharedOperatorTest_Properties_Test_gtest_registering_dummy_.p() =
        JSSharedOperatorTest_Properties_Test::AddToRegistry();
}

impl JSSharedOperatorTest_Properties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSSharedOperatorTest::dtor(this as *mut JSSharedOperatorTest); }
}

pub unsafe fn gtest_JSOperatorTestJSSharedOperatorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<SharedOperator>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<SharedOperator>>);
        {
            rt::temp!(t_1, ParamGenerator<SharedOperator>);
            ValuesIn_SharedOperator_5(t_1.p(), kSharedOperators.p());
            __Cr_make_tuple_T_1148_2ec47::<SharedOperator>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<SharedOperator>(ret, info);
}

pub unsafe fn gtest_JSOperatorTestJSSharedOperatorTest_EvalGenerator_(ret: *mut ParamGenerator<SharedOperator>) {
    ValuesIn_SharedOperator_5(ret, kSharedOperators.p());
}

pub static gtest_JSOperatorTestJSSharedOperatorTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_JSOperatorTestJSSharedOperatorTest_dummy_() {
    *gtest_JSOperatorTestJSSharedOperatorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<JSSharedOperatorTest, SharedOperator>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_JSSharedOperatorTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"JSSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                <basic_string<i8>>::ctor_0(t_4.p(), c"JSOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_JSOperatorTestJSSharedOperatorTest_EvalGenerator_),
            Some(gtest_JSOperatorTestJSSharedOperatorTest_EvalGenerateName_),
            c"../../test/unittests/compiler/js-operator-unittest.cc".as_ptr(),
            109,
        )
    };
}
