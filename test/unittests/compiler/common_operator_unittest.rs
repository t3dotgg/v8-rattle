// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/common-operator-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_f6ea_9f6ea, __Cr_unique_ptr_fa1a_1fa1a, make_unique_T_712, unique_ptr_0a88, unique_ptr_183d,
    unique_ptr_437e, unique_ptr_485a, unique_ptr_9302, unique_ptr_93be, unique_ptr_95b2, unique_ptr_afbf,
    unique_ptr_bde7, unique_ptr_ca71, unique_ptr_d006, unique_ptr_fdce,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_make_tuple_T_1148_2ec47, __Cr_tuple_39ed7};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{bit_equal_to_f32, bit_equal_to_f64};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::common_operator::{
    BranchHintOf, CommonOperatorBuilder, DeoptimizeParameters, IfValueParameters, IfValueParametersOf,
    ProjectionIndexOf, SelectParametersOf, branch_semantics, hash_value_DeoptimizeParameters,
    op_eq_IfValueParameters_ref, region_observability,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, OutputFrameStateCombine, frame_state_type, hash_value};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpEqualTo_f32, OpEqualTo_f64, OpHash_f32, OpHash_f64, OpParameter, Operator, Operator_vtable,
    compiler_OpEqualTo_686cf, compiler_OpHash_b52b5,
};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_1823, CmpHelperNE_FrameStateInfo_FrameStateInfo,
    internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CommonOperatorTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest,
    WithParamInterface, WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::ValuesIn_SharedOperator_7;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{
    AssertPred2Helper_bit_equal_to_f32_f32_f32, AssertPred2Helper_bit_equal_to_f64_f64_f64,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_DefaultParamName_T_384_2e593,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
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
    pub effect_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
    pub effect_output_count: i32,
    pub control_output_count: i32,
}

pub unsafe fn op_shl(os: *mut ostream, fop: *const SharedOperator) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, IrOpcode::Mnemonic((*fop).opcode))
}

pub static kSharedOperators: rt::Const<[SharedOperator; 7]> = rt::Const::new([
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::Dead as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kDead,
        properties: Flags::<u8, u8> { mask_: Operator::kFoldable, _of: std::marker::PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 0,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::IfTrue as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kIfTrue,
        properties: Flags::<u8, u8> { mask_: Operator::kKontrol, _of: std::marker::PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::IfFalse as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kIfFalse,
        properties: Flags::<u8, u8> { mask_: Operator::kKontrol, _of: std::marker::PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::IfSuccess as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kIfSuccess,
        properties: Flags::<u8, u8> { mask_: Operator::kKontrol, _of: std::marker::PhantomData },
        value_input_count: 0,
        effect_input_count: 0,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::IfException as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kIfException,
        properties: Flags::<u8, u8> { mask_: Operator::kKontrol, _of: std::marker::PhantomData },
        value_input_count: 0,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 1,
        effect_output_count: 1,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::Throw as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kThrow,
        properties: Flags::<u8, u8> { mask_: Operator::kKontrol, _of: std::marker::PhantomData },
        value_input_count: 0,
        effect_input_count: 1,
        control_input_count: 1,
        value_output_count: 0,
        effect_output_count: 0,
        control_output_count: 1,
    },
    SharedOperator {
        constructor: rt::MemberFn::new(
            CommonOperatorBuilder::Terminate as unsafe fn(*mut CommonOperatorBuilder) -> *const Operator,
        ),
        opcode: IrOpcode::kTerminate,
        properties: Flags::<u8, u8> { mask_: Operator::kKontrol, _of: std::marker::PhantomData },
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
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_WithParamInterface_SharedOperator: WithParamInterface<SharedOperator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_vtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTest),
    pub delete: unsafe fn(*mut CommonSharedOperatorTest),
    pub SetUp: unsafe fn(*mut CommonSharedOperatorTest),
    pub TearDown: unsafe fn(*mut CommonSharedOperatorTest),
    pub TestBody: unsafe fn(*mut CommonSharedOperatorTest),
    pub Setup: unsafe fn(*mut CommonSharedOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonSharedOperatorTest_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTest_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTest_vtable {
            destroy: CommonSharedOperatorTest::dtor,
            delete: |p0| unsafe {
                CommonSharedOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CommonSharedOperatorTest, base_WithParamInterface_SharedOperator) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(CommonSharedOperatorTest, base_WithParamInterface_SharedOperator))
                        as *mut CommonSharedOperatorTest,
                )
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(CommonSharedOperatorTest, base_WithParamInterface_SharedOperator))
                        as *mut CommonSharedOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(CommonSharedOperatorTest, base_WithParamInterface_SharedOperator))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl CommonSharedOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        (*this).base_WithParamInterface_SharedOperator = WithParamInterface::<SharedOperator>::testing_new_b049b();
        *(this as *mut *const rt::Table) = &raw const CommonSharedOperatorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_SharedOperator.vptr =
            &raw const CommonSharedOperatorTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<SharedOperator>::testing_dtor_423c8(
            &raw mut (*this).base_WithParamInterface_SharedOperator,
        );
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_InstancesAreGloballyShared_Test {
    pub base: CommonSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_InstancesAreGloballyShared_Test_vtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub delete: unsafe fn(*mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub SetUp: unsafe fn(*mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub TearDown: unsafe fn(*mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub TestBody: unsafe fn(*mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test),
    pub Setup: unsafe fn(
        *mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonSharedOperatorTest_InstancesAreGloballyShared_Test_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTest_InstancesAreGloballyShared_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTest_InstancesAreGloballyShared_Test_vtable {
            destroy: CommonSharedOperatorTest_InstancesAreGloballyShared_Test::dtor,
            delete: |p0| unsafe {
                CommonSharedOperatorTest_InstancesAreGloballyShared_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonSharedOperatorTest_InstancesAreGloballyShared_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTest_InstancesAreGloballyShared_Test,
            base.base_WithParamInterface_SharedOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test)
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_InstancesAreGloballyShared_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_SharedOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl CommonSharedOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_c37cc(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_CommonSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"CommonSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 68);
                t_2.live()
            }), c"CommonSharedOperatorTest".as_ptr(), c"InstancesAreGloballyShared".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_7f1d3()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 68);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonSharedOperatorTest::ctor(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonSharedOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const CommonSharedOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_9189c();
        rt::local!(common1, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(common2, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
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
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CommonSharedOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_CommonSharedOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_() {
    *CommonSharedOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_.p() =
        CommonSharedOperatorTest_InstancesAreGloballyShared_Test::AddToRegistry();
}

impl CommonSharedOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonSharedOperatorTest::dtor(this as *mut CommonSharedOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test {
    pub base: CommonSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub delete: unsafe fn(*mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub SetUp: unsafe fn(*mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TearDown: unsafe fn(*mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TestBody: unsafe fn(*mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test),
    pub Setup: unsafe fn(
        *mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
            destroy: CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor,
            delete: |p0| unsafe {
                CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test,
            base.base_WithParamInterface_SharedOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test)
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_SharedOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_c37cc(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_CommonSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"CommonSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 76);
                t_2.live()
            }), c"CommonSharedOperatorTest".as_ptr(), c"NumberOfInputsAndOutputs".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_98ede()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 76);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonSharedOperatorTest::ctor(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_9189c();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
                (*sop).constructor.adjust(common),
            );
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        81,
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
                c"sop.effect_input_count".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &raw const (*sop).effect_input_count,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        82,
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
                c"sop.control_input_count".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &raw const (*sop).control_input_count,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        83,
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
                c"sop.value_input_count + sop.effect_input_count + sop.control_input_count".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &(*sop)
                    .value_input_count
                    .wrapping_add((*sop).effect_input_count)
                    .wrapping_add((*sop).control_input_count),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        86,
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
                c"sop.value_output_count".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &raw const (*sop).value_output_count,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        88,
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
                c"sop.effect_output_count".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &raw const (*sop).effect_output_count,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        89,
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
                c"sop.control_output_count".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &raw const (*sop).control_output_count,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_() {
    *CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_.p() =
        CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test::AddToRegistry();
}

impl CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonSharedOperatorTest::dtor(this as *mut CommonSharedOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_OpcodeIsCorrect_Test {
    pub base: CommonSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_OpcodeIsCorrect_Test_vtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTest_OpcodeIsCorrect_Test),
    pub delete: unsafe fn(*mut CommonSharedOperatorTest_OpcodeIsCorrect_Test),
    pub SetUp: unsafe fn(*mut CommonSharedOperatorTest_OpcodeIsCorrect_Test),
    pub TearDown: unsafe fn(*mut CommonSharedOperatorTest_OpcodeIsCorrect_Test),
    pub TestBody: unsafe fn(*mut CommonSharedOperatorTest_OpcodeIsCorrect_Test),
    pub Setup: unsafe fn(*mut CommonSharedOperatorTest_OpcodeIsCorrect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonSharedOperatorTest_OpcodeIsCorrect_Test_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTest_OpcodeIsCorrect_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTest_OpcodeIsCorrect_Test_vtable {
            destroy: CommonSharedOperatorTest_OpcodeIsCorrect_Test::dtor,
            delete: |p0| unsafe {
                CommonSharedOperatorTest_OpcodeIsCorrect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonSharedOperatorTest_OpcodeIsCorrect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTest_OpcodeIsCorrect_Test,
            base.base_WithParamInterface_SharedOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_OpcodeIsCorrect_Test)
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_OpcodeIsCorrect_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_OpcodeIsCorrect_Test,
                    base.base_WithParamInterface_SharedOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl CommonSharedOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_c37cc(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_CommonSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"CommonSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 94);
                t_2.live()
            }), c"CommonSharedOperatorTest".as_ptr(), c"OpcodeIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_374a0()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 94);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonSharedOperatorTest::ctor(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonSharedOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const CommonSharedOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_9189c();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
                (*sop).constructor.adjust(common),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CommonSharedOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_CommonSharedOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_() {
    *CommonSharedOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_.p() =
        CommonSharedOperatorTest_OpcodeIsCorrect_Test::AddToRegistry();
}

impl CommonSharedOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonSharedOperatorTest::dtor(this as *mut CommonSharedOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_Properties_Test {
    pub base: CommonSharedOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonSharedOperatorTest_Properties_Test_vtable {
    pub destroy: unsafe fn(*mut CommonSharedOperatorTest_Properties_Test),
    pub delete: unsafe fn(*mut CommonSharedOperatorTest_Properties_Test),
    pub SetUp: unsafe fn(*mut CommonSharedOperatorTest_Properties_Test),
    pub TearDown: unsafe fn(*mut CommonSharedOperatorTest_Properties_Test),
    pub TestBody: unsafe fn(*mut CommonSharedOperatorTest_Properties_Test),
    pub Setup: unsafe fn(*mut CommonSharedOperatorTest_Properties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonSharedOperatorTest_Properties_Test_VTABLE: rt::Const<(
    rt::VTable<CommonSharedOperatorTest_Properties_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonSharedOperatorTest_Properties_Test_vtable {
            destroy: CommonSharedOperatorTest_Properties_Test::dtor,
            delete: |p0| unsafe {
                CommonSharedOperatorTest_Properties_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonSharedOperatorTest_Properties_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CommonSharedOperatorTest_Properties_Test,
            base.base_WithParamInterface_SharedOperator
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SharedOperator> {
            destroy: |p0| unsafe {
                CommonSharedOperatorTest_Properties_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_Properties_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_Properties_Test)
            },
            delete: |p0| unsafe {
                CommonSharedOperatorTest_Properties_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_Properties_Test,
                    base.base_WithParamInterface_SharedOperator
                ))
                    as *mut CommonSharedOperatorTest_Properties_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    CommonSharedOperatorTest_Properties_Test,
                    base.base_WithParamInterface_SharedOperator
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl CommonSharedOperatorTest_Properties_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::internal_AddTestPattern_i8_ptr_i8_ptr_TestMetaFactoryBase_SharedOperato_c37cc(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_CommonSharedOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"CommonSharedOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 102);
                t_2.live()
            }), c"CommonSharedOperatorTest".as_ptr(), c"Properties".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, SharedOperator>>()) as *mut TestMetaFactory<Self, SharedOperator>, TestMetaFactory::<Self, SharedOperator>::internal_new_5e369()) as *mut TestMetaFactoryBase<SharedOperator>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 102);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonSharedOperatorTest::ctor(this as *mut CommonSharedOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonSharedOperatorTest_Properties_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_SharedOperator.vptr =
            &raw const CommonSharedOperatorTest_Properties_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let sop = WithParamInterface::<SharedOperator>::testing_GetParam_9189c();
        let op: *const Operator =
            (*sop).constructor.get::<unsafe fn(*mut CommonOperatorBuilder) -> *const Operator, _>(common)(
                (*sop).constructor.adjust(common),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CommonSharedOperatorTest_Properties_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_CommonSharedOperatorTest_Properties_Test_gtest_registering_dummy_() {
    *CommonSharedOperatorTest_Properties_Test_gtest_registering_dummy_.p() =
        CommonSharedOperatorTest_Properties_Test::AddToRegistry();
}

impl CommonSharedOperatorTest_Properties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonSharedOperatorTest::dtor(this as *mut CommonSharedOperatorTest); }
}

pub unsafe fn gtest_CommonOperatorTestCommonSharedOperatorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<SharedOperator>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<SharedOperator>>);
        {
            rt::temp!(t_1, ParamGenerator<SharedOperator>);
            ValuesIn_SharedOperator_7(t_1.p(), kSharedOperators.p());
            __Cr_make_tuple_T_1148_2ec47::<SharedOperator>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<SharedOperator>(ret, info);
}

pub unsafe fn gtest_CommonOperatorTestCommonSharedOperatorTest_EvalGenerator_(
    ret: *mut ParamGenerator<SharedOperator>,
) {
    ValuesIn_SharedOperator_7(ret, kSharedOperators.p());
}

pub static gtest_CommonOperatorTestCommonSharedOperatorTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_CommonOperatorTestCommonSharedOperatorTest_dummy_() {
    *gtest_CommonOperatorTestCommonSharedOperatorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_CommonSharedOperatorTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"CommonSharedOperatorTest".as_ptr(),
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
                <basic_string<i8>>::ctor_0(t_4.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_CommonOperatorTestCommonSharedOperatorTest_EvalGenerator_),
            Some(gtest_CommonOperatorTestCommonSharedOperatorTest_EvalGenerateName_),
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
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub common_: CommonOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest),
    pub delete: unsafe fn(*mut CommonOperatorTest),
    pub SetUp: unsafe fn(*mut CommonOperatorTest),
    pub TearDown: unsafe fn(*mut CommonOperatorTest),
    pub TestBody: unsafe fn(*mut CommonOperatorTest),
    pub Setup: unsafe fn(*mut CommonOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_VTABLE: rt::Const<(rt::VTable<CommonOperatorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorTest_vtable {
            destroy: CommonOperatorTest::dtor,
            delete: |p0| unsafe {
                CommonOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const CommonOperatorTest_VTABLE.0.0.slots as *const rt::Table;
        CommonOperatorBuilder::ctor(
            &raw mut (*this).common_,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common_ }
}

pub static kArguments: rt::Const<[i32; 7]> = rt::Const::new([1, 5, 6, 42, 100, 10000, 65000]);

pub static kCases: rt::Const<[usize; 6]> = rt::Const::new([3, 4, 100, 255, 1024, 65000]);

pub static kFloatValues: rt::Const<[f32; 10]> = rt::Const::new([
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

pub static kInputCounts: rt::Const<[usize; 6]> = rt::Const::new([3, 4, 100, 255, 1024, 65000]);

pub static kInt32Values: rt::Const<[i32; 100]> = rt::Const::new([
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

pub static kBranchHints: rt::Const<[BranchHint; 3]> =
    rt::Const::new([branch_hint::kNone, branch_hint::kTrue, branch_hint::kFalse]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_End_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_End_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_End_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_End_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_End_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_End_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_End_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_End_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_End_Test_VTABLE: rt::Const<(rt::VTable<CommonOperatorTest_End_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorTest_End_Test_vtable {
            destroy: CommonOperatorTest_End_Test::dtor,
            delete: |p0| unsafe {
                CommonOperatorTest_End_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonOperatorTest_End_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorTest_End_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) = &raw const CommonOperatorTest_End_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for input_count in rt::values_in(kInputCounts.p()) {
            let mut input_count_done = false;
            while !input_count_done {
                {
                    rt::local!(gtest_trace_172, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_172,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            172,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<12>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"input_count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                input_count,
                            ),
                        );
                    }
                    let _gtest_trace_172 = rt::guard(gtest_trace_172);
                    while !input_count_done {
                        let op = CommonOperatorBuilder::End(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            input_count,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Value_u16(
                                &raw mut gtest_ar,
                                c"IrOpcode::kEnd".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcode::kEnd,
                                &Operator::opcode(op),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        174,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Property_Flags_Property_u8(
                                &raw mut gtest_ar,
                                c"Operator::kKontrol".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &Operator::kKontrol,
                                &Operator::properties(op),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        175,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::ValueInputCount(op),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        176,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        177,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_usize_u32(
                                &raw mut gtest_ar,
                                c"input_count".as_ptr(),
                                c"static_cast<uint32_t>(op->ControlInputCount())".as_ptr(),
                                &raw const input_count,
                                &(Operator::ControlInputCount(op) as u32),
                            );
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_14, Message);
                                    rt::temp!(t_16, AssertHelper);
                                    Message::ctor(t_14.p());
                                    let a_15 = t_14.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_16.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        178,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_16.live(), a_15);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_usize_u32(
                                &raw mut gtest_ar,
                                c"input_count".as_ptr(),
                                c"static_cast<uint32_t>( OperatorProperties::GetTotalInputCount(op))".as_ptr(),
                                &raw const input_count,
                                &(OperatorProperties::GetTotalInputCount(op) as u32),
                            );
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        180,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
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
                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_20, Message);
                                    rt::temp!(t_22, AssertHelper);
                                    Message::ctor(t_20.p());
                                    let a_21 = t_20.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_22.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        181,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_22.live(), a_21);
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
                            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_23, Message);
                                    rt::temp!(t_25, AssertHelper);
                                    Message::ctor(t_23.p());
                                    let a_24 = t_23.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_25.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        182,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_25.live(), a_24);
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
                            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_26, Message);
                                    rt::temp!(t_28, AssertHelper);
                                    Message::ctor(t_26.p());
                                    let a_27 = t_26.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_28.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        183,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_28.live(), a_27);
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

pub static CommonOperatorTest_End_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_End_Test_test_info_() {
    *CommonOperatorTest_End_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95b2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"End".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                171,
            ),
            unique_ptr_95b2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_End_Test>>(TestFactoryImpl::<
                    CommonOperatorTest_End_Test,
                >::internal_new_455b2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_End_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Return_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Return_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_Return_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_Return_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_Return_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_Return_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_Return_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_Return_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_Return_Test_VTABLE: rt::Const<(rt::VTable<CommonOperatorTest_Return_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorTest_Return_Test_vtable {
            destroy: CommonOperatorTest_Return_Test::dtor,
            delete: |p0| unsafe {
                CommonOperatorTest_Return_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonOperatorTest_Return_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorTest_Return_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_Return_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for input_count in rt::values_in(kArguments.p()) {
            let mut input_count_done = false;
            while !input_count_done {
                {
                    rt::local!(gtest_trace_189, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_189,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            189,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<12>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"input_count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                input_count,
                            ),
                        );
                    }
                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                    while !input_count_done {
                        let op = CommonOperatorBuilder::Return(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            input_count,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Value_u16(
                                &raw mut gtest_ar,
                                c"IrOpcode::kReturn".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcode::kReturn,
                                &Operator::opcode(op),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        191,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Property_Flags_Property_u8(
                                &raw mut gtest_ar,
                                c"Operator::kNoThrow".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &Operator::kNoThrow,
                                &Operator::properties(op),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        192,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"input_count + 1".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &input_count.wrapping_add(1),
                                &Operator::ValueInputCount(op),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        193,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        194,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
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
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_14, Message);
                                    rt::temp!(t_16, AssertHelper);
                                    Message::ctor(t_14.p());
                                    let a_15 = t_14.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_16.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        195,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_16.live(), a_15);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"3 + input_count".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &3i32.wrapping_add(input_count),
                                &OperatorProperties::GetTotalInputCount(op),
                            );
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        196,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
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
                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_20, Message);
                                    rt::temp!(t_22, AssertHelper);
                                    Message::ctor(t_20.p());
                                    let a_21 = t_20.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_22.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        197,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_22.live(), a_21);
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
                            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_23, Message);
                                    rt::temp!(t_25, AssertHelper);
                                    Message::ctor(t_23.p());
                                    let a_24 = t_23.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_25.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        198,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_25.live(), a_24);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &1,
                                &Operator::ControlOutputCount(op),
                            );
                            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_26, Message);
                                    rt::temp!(t_28, AssertHelper);
                                    Message::ctor(t_26.p());
                                    let a_27 = t_26.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_28.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        199,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_28.live(), a_27);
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

pub static CommonOperatorTest_Return_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_Return_Test_test_info_() {
    *CommonOperatorTest_Return_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Return".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_93be::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_Return_Test>>(TestFactoryImpl::<
                    CommonOperatorTest_Return_Test,
                >::internal_new_0f5ab(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_Return_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Branch_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Branch_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_Branch_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_Branch_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_Branch_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_Branch_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_Branch_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_Branch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_Branch_Test_VTABLE: rt::Const<(rt::VTable<CommonOperatorTest_Branch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorTest_Branch_Test_vtable {
            destroy: CommonOperatorTest_Branch_Test::dtor,
            delete: |p0| unsafe {
                CommonOperatorTest_Branch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonOperatorTest_Branch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorTest_Branch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_Branch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_205, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_205,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            205,
                            Message::op_shl_BranchHint(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"hint\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                hint,
                            ),
                        );
                    }
                    let _gtest_trace_205 = rt::guard(gtest_trace_205);
                    while !hint_done {
                        let op = CommonOperatorBuilder::Branch(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            hint,
                            branch_semantics::kUnspecified,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Value_u16(
                                &raw mut gtest_ar,
                                c"IrOpcode::kBranch".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcode::kBranch,
                                &Operator::opcode(op),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        207,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Property_Flags_Property_u8(
                                &raw mut gtest_ar,
                                c"Operator::kKontrol".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &Operator::kKontrol,
                                &Operator::properties(op),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        208,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_BranchHint_BranchHint(
                                &raw mut gtest_ar,
                                c"hint".as_ptr(),
                                c"BranchHintOf(op)".as_ptr(),
                                &raw const hint,
                                &BranchHintOf(op),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        209,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &1,
                                &Operator::ValueInputCount(op),
                            );
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        210,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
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
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_14, Message);
                                    rt::temp!(t_16, AssertHelper);
                                    Message::ctor(t_14.p());
                                    let a_15 = t_14.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_16.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        211,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_16.live(), a_15);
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
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        212,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"2".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &2,
                                &OperatorProperties::GetTotalInputCount(op),
                            );
                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_20, Message);
                                    rt::temp!(t_22, AssertHelper);
                                    Message::ctor(t_20.p());
                                    let a_21 = t_20.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_22.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        213,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_22.live(), a_21);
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
                                    rt::temp!(t_23, Message);
                                    rt::temp!(t_25, AssertHelper);
                                    Message::ctor(t_23.p());
                                    let a_24 = t_23.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_25.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        214,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_25.live(), a_24);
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
                            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_26, Message);
                                    rt::temp!(t_28, AssertHelper);
                                    Message::ctor(t_26.p());
                                    let a_27 = t_26.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_28.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        215,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_28.live(), a_27);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"2".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &2,
                                &Operator::ControlOutputCount(op),
                            );
                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_29, Message);
                                    rt::temp!(t_31, AssertHelper);
                                    Message::ctor(t_29.p());
                                    let a_30 = t_29.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_31.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        216,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_31.live(), a_30);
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

pub static CommonOperatorTest_Branch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_Branch_Test_test_info_() {
    *CommonOperatorTest_Branch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_afbf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Branch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                204,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                204,
            ),
            unique_ptr_afbf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_Branch_Test>>(TestFactoryImpl::<
                    CommonOperatorTest_Branch_Test,
                >::internal_new_6a87f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_Branch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Switch_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Switch_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_Switch_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_Switch_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_Switch_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_Switch_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_Switch_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_Switch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_Switch_Test_VTABLE: rt::Const<(rt::VTable<CommonOperatorTest_Switch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorTest_Switch_Test_vtable {
            destroy: CommonOperatorTest_Switch_Test::dtor,
            delete: |p0| unsafe {
                CommonOperatorTest_Switch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonOperatorTest_Switch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorTest_Switch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_Switch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for cases in rt::values_in(kCases.p()) {
            let mut cases_done = false;
            while !cases_done {
                {
                    rt::local!(gtest_trace_222, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_222,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            222,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"cases\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                cases,
                            ),
                        );
                    }
                    let _gtest_trace_222 = rt::guard(gtest_trace_222);
                    while !cases_done {
                        let op = CommonOperatorBuilder::Switch(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            cases,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Value_u16(
                                &raw mut gtest_ar,
                                c"IrOpcode::kSwitch".as_ptr(),
                                c"op->opcode()".as_ptr(),
                                &IrOpcode::kSwitch,
                                &Operator::opcode(op),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        224,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Property_Flags_Property_u8(
                                &raw mut gtest_ar,
                                c"Operator::kKontrol".as_ptr(),
                                c"op->properties()".as_ptr(),
                                &Operator::kKontrol,
                                &Operator::properties(op),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        225,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &1,
                                &Operator::ValueInputCount(op),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        226,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        227,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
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
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_14, Message);
                                    rt::temp!(t_16, AssertHelper);
                                    Message::ctor(t_14.p());
                                    let a_15 = t_14.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_16.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        228,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_16.live(), a_15);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"2".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &2,
                                &OperatorProperties::GetTotalInputCount(op),
                            );
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        229,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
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
                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_20, Message);
                                    rt::temp!(t_22, AssertHelper);
                                    Message::ctor(t_20.p());
                                    let a_21 = t_20.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_22.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        230,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_22.live(), a_21);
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
                            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_23, Message);
                                    rt::temp!(t_25, AssertHelper);
                                    Message::ctor(t_23.p());
                                    let a_24 = t_23.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_25.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        231,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_25.live(), a_24);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"static_cast<int>(cases)".as_ptr(),
                                c"op->ControlOutputCount()".as_ptr(),
                                &(cases as i32),
                                &Operator::ControlOutputCount(op),
                            );
                            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_26, Message);
                                    rt::temp!(t_28, AssertHelper);
                                    Message::ctor(t_26.p());
                                    let a_27 = t_26.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_28.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        232,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_28.live(), a_27);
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

pub static CommonOperatorTest_Switch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_Switch_Test_test_info_() {
    *CommonOperatorTest_Switch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_437e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Switch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                221,
            ),
            unique_ptr_437e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_Switch_Test>>(TestFactoryImpl::<
                    CommonOperatorTest_Switch_Test,
                >::internal_new_415e8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_Switch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_IfValue_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_IfValue_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_IfValue_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_IfValue_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_IfValue_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_IfValue_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_IfValue_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_IfValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_IfValue_Test_VTABLE: rt::Const<(rt::VTable<CommonOperatorTest_IfValue_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorTest_IfValue_Test_vtable {
            destroy: CommonOperatorTest_IfValue_Test::dtor,
            delete: |p0| unsafe {
                CommonOperatorTest_IfValue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonOperatorTest_IfValue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorTest_IfValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_IfValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for value in rt::values_in(kInt32Values.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace_238, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_238,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            238,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace_238 = rt::guard(gtest_trace_238);
                    while !value_done {
                        for order in rt::values_in(kInt32Values.p()) {
                            let mut order_done = false;
                            while !order_done {
                                {
                                    rt::local!(gtest_trace_239, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_239,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            239,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<6>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        rt::literal(b"order\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                order,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_239 = rt::guard(gtest_trace_239);
                                    while !order_done {
                                        let op = CommonOperatorBuilder::IfValue(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            value,
                                            order,
                                            branch_hint::kNone,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_Value_u16(
                                                &raw mut gtest_ar,
                                                c"IrOpcode::kIfValue".as_ptr(),
                                                c"op->opcode()".as_ptr(),
                                                &IrOpcode::kIfValue,
                                                &Operator::opcode(op),
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_5.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        241,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_Property_Flags_Property_u8(
                                                &raw mut gtest_ar,
                                                c"Operator::kKontrol".as_ptr(),
                                                c"op->properties()".as_ptr(),
                                                &Operator::kKontrol,
                                                &Operator::properties(op),
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_6, Message);
                                                    rt::temp!(t_8, AssertHelper);
                                                    Message::ctor(t_6.p());
                                                    let a_7 = t_6.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_8.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        242,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_8.live(), a_7);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_cb43(
                                                &raw mut gtest_ar,
                                                c"IfValueParameters(value, order)".as_ptr(),
                                                c"IfValueParametersOf(op)".as_ptr(),
                                                &IfValueParameters::new(value, order, branch_hint::kNone),
                                                IfValueParametersOf(op),
                                            );
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_9, Message);
                                                    rt::temp!(t_11, AssertHelper);
                                                    Message::ctor(t_9.p());
                                                    let a_10 = t_9.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_11.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        243,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_11.live(), a_10);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i32_i32(
                                                &raw mut gtest_ar,
                                                c"0".as_ptr(),
                                                c"op->ValueInputCount()".as_ptr(),
                                                &0,
                                                &Operator::ValueInputCount(op),
                                            );
                                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_12, Message);
                                                    rt::temp!(t_14, AssertHelper);
                                                    Message::ctor(t_12.p());
                                                    let a_13 = t_12.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_14.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        244,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_14.live(), a_13);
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
                                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_15, Message);
                                                    rt::temp!(t_17, AssertHelper);
                                                    Message::ctor(t_15.p());
                                                    let a_16 = t_15.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_17.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        245,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_17.live(), a_16);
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
                                                    rt::temp!(t_18, Message);
                                                    rt::temp!(t_20, AssertHelper);
                                                    Message::ctor(t_18.p());
                                                    let a_19 = t_18.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_20.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        246,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_20.live(), a_19);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i32_i32(
                                                &raw mut gtest_ar,
                                                c"1".as_ptr(),
                                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                                &1,
                                                &OperatorProperties::GetTotalInputCount(op),
                                            );
                                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_23.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        247,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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
                                                    rt::temp!(t_24, Message);
                                                    rt::temp!(t_26, AssertHelper);
                                                    Message::ctor(t_24.p());
                                                    let a_25 = t_24.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_26.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        248,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_26.live(), a_25);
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
                                            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_27, Message);
                                                    rt::temp!(t_29, AssertHelper);
                                                    Message::ctor(t_27.p());
                                                    let a_28 = t_27.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_29.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        249,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_29.live(), a_28);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i32_i32(
                                                &raw mut gtest_ar,
                                                c"1".as_ptr(),
                                                c"op->ControlOutputCount()".as_ptr(),
                                                &1,
                                                &Operator::ControlOutputCount(op),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        250,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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
        rt::check!(
            !op_eq_IfValueParameters_ref(
                &IfValueParameters::new(0, 0, branch_hint::kNone),
                &IfValueParameters::new(1, 0, branch_hint::kNone)
            ),
            V8_Fatal,
            c"!(IfValueParameters(0, 0) == IfValueParameters(1, 0))"
        );
        rt::check!(
            !op_eq_IfValueParameters_ref(
                &IfValueParameters::new(0, 0, branch_hint::kNone),
                &IfValueParameters::new(0, 1, branch_hint::kNone)
            ),
            V8_Fatal,
            c"!(IfValueParameters(0, 0) == IfValueParameters(0, 1))"
        );
        rt::check!(
            !op_eq_IfValueParameters_ref(
                &IfValueParameters::new(0, 1, branch_hint::kFalse),
                &IfValueParameters::new(0, 1, branch_hint::kTrue)
            ),
            V8_Fatal,
            c"!(IfValueParameters(0, 1, BranchHint::kFalse) == IfValueParameters(0, 1, BranchHint::kTrue))"
        );
    }
}

pub static CommonOperatorTest_IfValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_IfValue_Test_test_info_() {
    *CommonOperatorTest_IfValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fa1a_1fa1a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                237,
            ),
            __Cr_unique_ptr_fa1a_1fa1a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_IfValue_Test>>(TestFactoryImpl::<
                    CommonOperatorTest_IfValue_Test,
                >::internal_new_d8d37(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_IfValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Select_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Select_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_Select_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_Select_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_Select_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_Select_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_Select_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_Select_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_Select_Test_VTABLE: rt::Const<(rt::VTable<CommonOperatorTest_Select_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorTest_Select_Test_vtable {
            destroy: CommonOperatorTest_Select_Test::dtor,
            delete: |p0| unsafe {
                CommonOperatorTest_Select_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CommonOperatorTest_Select_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorTest_Select_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_Select_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for rep in rt::values_in(CommonOperatorTest_Select_Test_TestBody_kMachineRepresentations.p()) {
            let mut rep_done = false;
            while !rep_done {
                {
                    rt::local!(gtest_trace_270, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_270,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            270,
                            Message::op_shl_MachineRepresentation(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<4>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"rep\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                rep,
                            ),
                        );
                    }
                    let _gtest_trace_270 = rt::guard(gtest_trace_270);
                    while !rep_done {
                        for hint in rt::values_in(kBranchHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_271, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_271,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            271,
                                            Message::op_shl_BranchHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        rt::literal(b"hint\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_271 = rt::guard(gtest_trace_271);
                                    while !hint_done {
                                        let op = CommonOperatorBuilder::Select(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            rep,
                                            hint,
                                            branch_semantics::kUnspecified,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_Value_u16(
                                                &raw mut gtest_ar,
                                                c"IrOpcode::kSelect".as_ptr(),
                                                c"op->opcode()".as_ptr(),
                                                &IrOpcode::kSelect,
                                                &Operator::opcode(op),
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_5.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        273,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_Property_Flags_Property_u8(
                                                &raw mut gtest_ar,
                                                c"Operator::kPure".as_ptr(),
                                                c"op->properties()".as_ptr(),
                                                &Operator::kPure,
                                                &Operator::properties(op),
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_6, Message);
                                                    rt::temp!(t_8, AssertHelper);
                                                    Message::ctor(t_6.p());
                                                    let a_7 = t_6.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_8.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        274,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_8.live(), a_7);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_fcee(
                                                &raw mut gtest_ar,
                                                c"rep".as_ptr(),
                                                c"SelectParametersOf(op).representation()".as_ptr(),
                                                &raw const rep,
                                                &(*SelectParametersOf(op)).representation(),
                                            );
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_9, Message);
                                                    rt::temp!(t_11, AssertHelper);
                                                    Message::ctor(t_9.p());
                                                    let a_10 = t_9.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_11.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        275,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_11.live(), a_10);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_BranchHint_BranchHint(
                                                &raw mut gtest_ar,
                                                c"hint".as_ptr(),
                                                c"SelectParametersOf(op).hint()".as_ptr(),
                                                &raw const hint,
                                                &(*SelectParametersOf(op)).hint(),
                                            );
                                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_12, Message);
                                                    rt::temp!(t_14, AssertHelper);
                                                    Message::ctor(t_12.p());
                                                    let a_13 = t_12.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_14.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        276,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_14.live(), a_13);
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
                                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_15, Message);
                                                    rt::temp!(t_17, AssertHelper);
                                                    Message::ctor(t_15.p());
                                                    let a_16 = t_15.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_17.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        277,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_17.live(), a_16);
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
                                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_18, Message);
                                                    rt::temp!(t_20, AssertHelper);
                                                    Message::ctor(t_18.p());
                                                    let a_19 = t_18.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_20.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        278,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_20.live(), a_19);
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
                                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_23.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        279,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_23.live(), a_22);
                                                }
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i32_i32(
                                                &raw mut gtest_ar,
                                                c"3".as_ptr(),
                                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                                &3,
                                                &OperatorProperties::GetTotalInputCount(op),
                                            );
                                            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_24, Message);
                                                    rt::temp!(t_26, AssertHelper);
                                                    Message::ctor(t_24.p());
                                                    let a_25 = t_24.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_26.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        280,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_26.live(), a_25);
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
                                            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_27, Message);
                                                    rt::temp!(t_29, AssertHelper);
                                                    Message::ctor(t_27.p());
                                                    let a_28 = t_27.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_29.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        281,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_29.live(), a_28);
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
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        282,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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
                                            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_33, Message);
                                                    rt::temp!(t_35, AssertHelper);
                                                    Message::ctor(t_33.p());
                                                    let a_34 = t_33.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_35.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        283,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_35.live(), a_34);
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

pub static CommonOperatorTest_Select_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_Select_Test_test_info_() {
    *CommonOperatorTest_Select_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_183d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Select".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_183d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_Select_Test>>(TestFactoryImpl::<
                    CommonOperatorTest_Select_Test,
                >::internal_new_45872(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_Select_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

pub static CommonOperatorTest_Select_Test_TestBody_kMachineRepresentations: rt::Const<[MachineRepresentation; 8]> =
    rt::Const::new([
        machine_representation::kBit,
        machine_representation::kWord8,
        machine_representation::kWord16,
        machine_representation::kWord32,
        machine_representation::kWord64,
        machine_representation::kFloat32,
        machine_representation::kFloat64,
        machine_representation::kTagged,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Float32Constant_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Float32Constant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_Float32Constant_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_Float32Constant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_Float32Constant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_Float32Constant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_Float32Constant_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_Float32Constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_Float32Constant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_Float32Constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_Float32Constant_Test_vtable {
        destroy: CommonOperatorTest_Float32Constant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_Float32Constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_Float32Constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_Float32Constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_Float32Constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for value in rt::values_in(kFloatValues.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace_290, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_290,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            290,
                            Message::op_shl_f32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace_290 = rt::guard(gtest_trace_290);
                    while !value_done {
                        let op = CommonOperatorBuilder::Float32Constant(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            value,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            AssertPred2Helper_bit_equal_to_f32_f32_f32(
                                &raw mut gtest_ar,
                                c"base::bit_equal_to<float>()".as_ptr(),
                                c"value".as_ptr(),
                                c"OpParameter<float>(op)".as_ptr(),
                                rt::zeroed!(bit_equal_to_f32),
                                &raw const value,
                                OpParameter::<f32, OpEqualTo_f32, OpHash_f32>(op),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        292,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::ValueInputCount(op),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        293,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &0,
                                &OperatorProperties::GetTotalInputCount(op),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        294,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        295,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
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
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_14, Message);
                                    rt::temp!(t_16, AssertHelper);
                                    Message::ctor(t_14.p());
                                    let a_15 = t_14.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_16.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        296,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_16.live(), a_15);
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
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        297,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for v1 in rt::values_in(kFloatValues.p()) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_299, ScopedTrace);
                    {
                        rt::temp!(t_20, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_299,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            299,
                            Message::op_shl_f32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
                                        {
                                            Message::ctor(t_20.p());
                                            t_20.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_299 = rt::guard(gtest_trace_299);
                    while !v1_done {
                        for v2 in rt::values_in(kFloatValues.p()) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_300, ScopedTrace);
                                    {
                                        rt::temp!(t_21, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_300,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            300,
                                            Message::op_shl_f32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
                                                        {
                                                            Message::ctor(t_21.p());
                                                            t_21.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_300 = rt::guard(gtest_trace_300);
                                    while !v2_done {
                                        let op1 = CommonOperatorBuilder::Float32Constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v1,
                                        );
                                        let op2 = CommonOperatorBuilder::Float32Constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v2,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_bool_bool(
                                                &raw mut gtest_ar,
                                                c"base::bit_cast<uint32_t>(v1) == base::bit_cast<uint32_t>(v2)"
                                                    .as_ptr(),
                                                c"op1->Equals(op2)".as_ptr(),
                                                &(base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const v1)
                                                    == base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const v2)),
                                                &((**(op1 as *const *const Operator_vtable)).Equals)(op1, op2),
                                            );
                                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_22, Message);
                                                    rt::temp!(t_24, AssertHelper);
                                                    Message::ctor(t_22.p());
                                                    let a_23 = t_22.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_24.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        304,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_24.live(), a_23);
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

pub static CommonOperatorTest_Float32Constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_Float32Constant_Test_test_info_() {
    *CommonOperatorTest_Float32Constant_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_f6ea_9f6ea);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Float32Constant".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_CommonOperatorTest(),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    289,
                ),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    289,
                ),
                __Cr_unique_ptr_f6ea_9f6ea::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_Float32Constant_Test>>(
                        TestFactoryImpl::<CommonOperatorTest_Float32Constant_Test>::internal_new_bcd3c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CommonOperatorTest_Float32Constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Float64Constant_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Float64Constant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_Float64Constant_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_Float64Constant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_Float64Constant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_Float64Constant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_Float64Constant_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_Float64Constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_Float64Constant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_Float64Constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_Float64Constant_Test_vtable {
        destroy: CommonOperatorTest_Float64Constant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_Float64Constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_Float64Constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_Float64Constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_Float64Constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for at_1 in rt::each_in(kFloatValues.p()) {
            let value = *at_1 as f64;
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace_311, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_311,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            311,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace_311 = rt::guard(gtest_trace_311);
                    while !value_done {
                        let op = CommonOperatorBuilder::Float64Constant(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            value,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            AssertPred2Helper_bit_equal_to_f64_f64_f64(
                                &raw mut gtest_ar,
                                c"base::bit_equal_to<double>()".as_ptr(),
                                c"value".as_ptr(),
                                c"OpParameter<Float64>(op).get_scalar()".as_ptr(),
                                rt::zeroed!(bit_equal_to_f64),
                                &raw const value,
                                &Float64::get_scalar(OpParameter::<
                                    Float64,
                                    compiler_OpEqualTo_686cf<Float64>,
                                    compiler_OpHash_b52b5<Float64>,
                                >(op)),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        314,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::ValueInputCount(op),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        315,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &0,
                                &OperatorProperties::GetTotalInputCount(op),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        316,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        317,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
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
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_14, Message);
                                    rt::temp!(t_16, AssertHelper);
                                    Message::ctor(t_14.p());
                                    let a_15 = t_14.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_16.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        318,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_16.live(), a_15);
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
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        319,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for at_2 in rt::each_in(kFloatValues.p()) {
            let v1 = *at_2 as f64;
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_321, ScopedTrace);
                    {
                        rt::temp!(t_20, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_321,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            321,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
                                        {
                                            Message::ctor(t_20.p());
                                            t_20.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_321 = rt::guard(gtest_trace_321);
                    while !v1_done {
                        for at_3 in rt::each_in(kFloatValues.p()) {
                            let v2 = *at_3 as f64;
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_322, ScopedTrace);
                                    {
                                        rt::temp!(t_21, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_322,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            322,
                                            Message::op_shl_f64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
                                                        {
                                                            Message::ctor(t_21.p());
                                                            t_21.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_322 = rt::guard(gtest_trace_322);
                                    while !v2_done {
                                        let op1 = CommonOperatorBuilder::Float64Constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v1,
                                        );
                                        let op2 = CommonOperatorBuilder::Float64Constant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v2,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_bool_bool(
                                                &raw mut gtest_ar,
                                                c"base::bit_cast<uint64_t>(v1) == base::bit_cast<uint64_t>(v2)"
                                                    .as_ptr(),
                                                c"op1->Equals(op2)".as_ptr(),
                                                &(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const v1)
                                                    == base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const v2)),
                                                &((**(op1 as *const *const Operator_vtable)).Equals)(op1, op2),
                                            );
                                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_22, Message);
                                                    rt::temp!(t_24, AssertHelper);
                                                    Message::ctor(t_22.p());
                                                    let a_23 = t_22.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_24.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        326,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_24.live(), a_23);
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

pub static CommonOperatorTest_Float64Constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_Float64Constant_Test_test_info_() {
    *CommonOperatorTest_Float64Constant_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fdce);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Float64Constant".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_CommonOperatorTest(),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    310,
                ),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    310,
                ),
                unique_ptr_fdce::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_Float64Constant_Test>>(
                        TestFactoryImpl::<CommonOperatorTest_Float64Constant_Test>::internal_new_b99f0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CommonOperatorTest_Float64Constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_NumberConstant_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_NumberConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_NumberConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_NumberConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_NumberConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_NumberConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_NumberConstant_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_NumberConstant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_NumberConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_NumberConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_NumberConstant_Test_vtable {
        destroy: CommonOperatorTest_NumberConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_NumberConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_NumberConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_NumberConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_NumberConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for at_1 in rt::each_in(kFloatValues.p()) {
            let value = *at_1 as f64;
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace_333, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_333,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            333,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace_333 = rt::guard(gtest_trace_333);
                    while !value_done {
                        let op = CommonOperatorBuilder::NumberConstant(
                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                            value,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            AssertPred2Helper_bit_equal_to_f64_f64_f64(
                                &raw mut gtest_ar,
                                c"base::bit_equal_to<double>()".as_ptr(),
                                c"value".as_ptr(),
                                c"OpParameter<double>(op)".as_ptr(),
                                rt::zeroed!(bit_equal_to_f64),
                                &raw const value,
                                OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(op),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        335,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"op->ValueInputCount()".as_ptr(),
                                &0,
                                &Operator::ValueInputCount(op),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        336,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"0".as_ptr(),
                                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                &0,
                                &OperatorProperties::GetTotalInputCount(op),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        337,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        338,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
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
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_14, Message);
                                    rt::temp!(t_16, AssertHelper);
                                    Message::ctor(t_14.p());
                                    let a_15 = t_14.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_16.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        339,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_16.live(), a_15);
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
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                        340,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for at_2 in rt::each_in(kFloatValues.p()) {
            let v1 = *at_2 as f64;
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_342, ScopedTrace);
                    {
                        rt::temp!(t_20, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_342,
                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                            342,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
                                        {
                                            Message::ctor(t_20.p());
                                            t_20.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_342 = rt::guard(gtest_trace_342);
                    while !v1_done {
                        for at_3 in rt::each_in(kFloatValues.p()) {
                            let v2 = *at_3 as f64;
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_343, ScopedTrace);
                                    {
                                        rt::temp!(t_21, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_343,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            343,
                                            Message::op_shl_f64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
                                                        {
                                                            Message::ctor(t_21.p());
                                                            t_21.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_343 = rt::guard(gtest_trace_343);
                                    while !v2_done {
                                        let op1 = CommonOperatorBuilder::NumberConstant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v1,
                                        );
                                        let op2 = CommonOperatorBuilder::NumberConstant(
                                            CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                            v2,
                                        );
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_bool_bool(
                                                &raw mut gtest_ar,
                                                c"base::bit_cast<uint64_t>(v1) == base::bit_cast<uint64_t>(v2)"
                                                    .as_ptr(),
                                                c"op1->Equals(op2)".as_ptr(),
                                                &(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const v1)
                                                    == base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const v2)),
                                                &((**(op1 as *const *const Operator_vtable)).Equals)(op1, op2),
                                            );
                                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_22, Message);
                                                    rt::temp!(t_24, AssertHelper);
                                                    Message::ctor(t_22.p());
                                                    let a_23 = t_22.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_24.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/compiler/common-operator-unittest.cc"
                                                            .as_ptr(),
                                                        347,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_24.live(), a_23);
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

pub static CommonOperatorTest_NumberConstant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_NumberConstant_Test_test_info_() {
    *CommonOperatorTest_NumberConstant_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ca71);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NumberConstant".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_CommonOperatorTest(),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    332,
                ),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    332,
                ),
                unique_ptr_ca71::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_NumberConstant_Test>>(
                        TestFactoryImpl::<CommonOperatorTest_NumberConstant_Test>::internal_new_a039f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CommonOperatorTest_NumberConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_BeginRegion_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_BeginRegion_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_BeginRegion_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_BeginRegion_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_BeginRegion_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_BeginRegion_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_BeginRegion_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_BeginRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_BeginRegion_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_BeginRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_BeginRegion_Test_vtable {
        destroy: CommonOperatorTest_BeginRegion_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_BeginRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_BeginRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_BeginRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_BeginRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let op = CommonOperatorBuilder::BeginRegion(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            region_observability::kObservable,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
                &Operator::EffectInputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        357,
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
                c"1".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &1,
                &OperatorProperties::GetTotalInputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        358,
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
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::ControlOutputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        359,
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
                c"1".as_ptr(),
                c"op->EffectOutputCount()".as_ptr(),
                &1,
                &Operator::EffectOutputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        360,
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
                c"0".as_ptr(),
                c"op->ValueOutputCount()".as_ptr(),
                &0,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let op = CommonOperatorBuilder::BeginRegion(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            region_observability::kNotObservable,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
                &Operator::EffectInputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        366,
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
                c"1".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &1,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        367,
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
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::ControlOutputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        368,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        369,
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
                c"op->ValueOutputCount()".as_ptr(),
                &0,
                &Operator::ValueOutputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static CommonOperatorTest_BeginRegion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_BeginRegion_Test_test_info_() {
    *CommonOperatorTest_BeginRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a88);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BeginRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                353,
            ),
            unique_ptr_0a88::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_BeginRegion_Test>>(TestFactoryImpl::<
                        CommonOperatorTest_BeginRegion_Test,
                    >::internal_new_d2b4e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_BeginRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_FinishRegion_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_FinishRegion_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_FinishRegion_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_FinishRegion_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_FinishRegion_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_FinishRegion_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_FinishRegion_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_FinishRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_FinishRegion_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_FinishRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_FinishRegion_Test_vtable {
        destroy: CommonOperatorTest_FinishRegion_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_FinishRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_FinishRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_FinishRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_FinishRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let op = CommonOperatorBuilder::FinishRegion(CommonOperatorTest::common(this as *mut CommonOperatorTest));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &1,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        376,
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
                c"1".as_ptr(),
                c"op->EffectInputCount()".as_ptr(),
                &1,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        377,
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
                c"2".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &2,
                &OperatorProperties::GetTotalInputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        378,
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
                c"0".as_ptr(),
                c"op->ControlOutputCount()".as_ptr(),
                &0,
                &Operator::ControlOutputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        379,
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
                c"op->EffectOutputCount()".as_ptr(),
                &1,
                &Operator::EffectOutputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        380,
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
                c"op->ValueOutputCount()".as_ptr(),
                &1,
                &Operator::ValueOutputCount(op),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static CommonOperatorTest_FinishRegion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_FinishRegion_Test_test_info_() {
    *CommonOperatorTest_FinishRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bde7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinishRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                374,
            ),
            unique_ptr_bde7::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_FinishRegion_Test>>(TestFactoryImpl::<
                        CommonOperatorTest_FinishRegion_Test,
                    >::internal_new_6c0fe(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_FinishRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Projection_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_Projection_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_Projection_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_Projection_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_Projection_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_Projection_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_Projection_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_Projection_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_Projection_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_Projection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_Projection_Test_vtable {
        destroy: CommonOperatorTest_Projection_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_Projection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_Projection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_Projection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_Projection_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut index_i: usize = 0;
        while index_i <= 3 {
            let mut index_done = false;
            while !index_done {
                let index = index_i;
                while !index_done {
                    {
                        rt::local!(gtest_trace_385, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_385,
                                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                385,
                                Message::op_shl_usize(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            rt::literal(b"index\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    index,
                                ),
                            );
                        }
                        let _gtest_trace_385 = rt::guard(gtest_trace_385);
                        while !index_done {
                            let op = CommonOperatorBuilder::Projection(
                                CommonOperatorTest::common(this as *mut CommonOperatorTest),
                                index,
                            );
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_usize_usize(
                                    &raw mut gtest_ar,
                                    c"index".as_ptr(),
                                    c"ProjectionIndexOf(op)".as_ptr(),
                                    &raw const index,
                                    &ProjectionIndexOf(op),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            387,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"1".as_ptr(),
                                    c"op->ValueInputCount()".as_ptr(),
                                    &1,
                                    &Operator::ValueInputCount(op),
                                );
                                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_5, Message);
                                        rt::temp!(t_7, AssertHelper);
                                        Message::ctor(t_5.p());
                                        let a_6 = t_5.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_7.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            388,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_7.live(), a_6);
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
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            389,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"2".as_ptr(),
                                    c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                                    &2,
                                    &OperatorProperties::GetTotalInputCount(op),
                                );
                                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_11, Message);
                                        rt::temp!(t_13, AssertHelper);
                                        Message::ctor(t_11.p());
                                        let a_12 = t_11.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_13.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            390,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_13.live(), a_12);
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
                                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_14, Message);
                                        rt::temp!(t_16, AssertHelper);
                                        Message::ctor(t_14.p());
                                        let a_15 = t_14.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_16.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            391,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_16.live(), a_15);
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
                                        rt::temp!(t_17, Message);
                                        rt::temp!(t_19, AssertHelper);
                                        Message::ctor(t_17.p());
                                        let a_18 = t_17.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_19.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            392,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_19.live(), a_18);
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
                                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_20, Message);
                                        rt::temp!(t_22, AssertHelper);
                                        Message::ctor(t_20.p());
                                        let a_21 = t_20.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_22.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                                            393,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_22.live(), a_21);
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

pub static CommonOperatorTest_Projection_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_Projection_Test_test_info_() {
    *CommonOperatorTest_Projection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d006);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Projection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                384,
            ),
            unique_ptr_d006::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_Projection_Test>>(TestFactoryImpl::<
                    CommonOperatorTest_Projection_Test,
                >::internal_new_37b28(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_Projection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_DeoptimizeParameters_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_DeoptimizeParameters_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_DeoptimizeParameters_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_DeoptimizeParameters_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_DeoptimizeParameters_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_DeoptimizeParameters_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_DeoptimizeParameters_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_DeoptimizeParameters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_DeoptimizeParameters_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_DeoptimizeParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_DeoptimizeParameters_Test_vtable {
        destroy: CommonOperatorTest_DeoptimizeParameters_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_DeoptimizeParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_DeoptimizeParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_DeoptimizeParameters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_DeoptimizeParameters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let feedback1 = FeedbackSource::new();
        rt::local!(feedback2, FeedbackSource);
        FeedbackSource::ctor_Handle_FeedbackVector(
            feedback2,
            Handle::<FeedbackVector>::new(),
            FeedbackSlot::new_i32(0),
        );
        let p1 = DeoptimizeParameters::new(deoptimize_reason::kNotASmi, feedback1);
        let p2 = DeoptimizeParameters::new(deoptimize_reason::kNotASmi, feedback1);
        let p3 = DeoptimizeParameters::new(deoptimize_reason::kWrongMap, feedback1);
        let p4 = DeoptimizeParameters::new(deoptimize_reason::kNotASmi, *feedback2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ed47(&raw mut gtest_ar, c"p1".as_ptr(), c"p2".as_ptr(), &raw const p1, &raw const p2);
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_value(p1)".as_ptr(),
                c"hash_value(p2)".as_ptr(),
                &hash_value_DeoptimizeParameters(p1),
                &hash_value_DeoptimizeParameters(p2),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_1823(&raw mut gtest_ar, c"p1".as_ptr(), c"p3".as_ptr(), &raw const p1, &raw const p3);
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(p1)".as_ptr(),
                c"hash_value(p3)".as_ptr(),
                &hash_value_DeoptimizeParameters(p1),
                &hash_value_DeoptimizeParameters(p3),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_1823(&raw mut gtest_ar, c"p1".as_ptr(), c"p4".as_ptr(), &raw const p1, &raw const p4);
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(p1)".as_ptr(),
                c"hash_value(p4)".as_ptr(),
                &hash_value_DeoptimizeParameters(p1),
                &hash_value_DeoptimizeParameters(p4),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static CommonOperatorTest_DeoptimizeParameters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_DeoptimizeParameters_Test_test_info_() {
    *CommonOperatorTest_DeoptimizeParameters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9302);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorTest(),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                397,
            ),
            unique_ptr_9302::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_DeoptimizeParameters_Test>>(
                    TestFactoryImpl::<CommonOperatorTest_DeoptimizeParameters_Test>::internal_new_e1e95(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorTest_DeoptimizeParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_FrameStateInfo_Test {
    pub base: CommonOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorTest_FrameStateInfo_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorTest_FrameStateInfo_Test),
    pub delete: unsafe fn(*mut CommonOperatorTest_FrameStateInfo_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorTest_FrameStateInfo_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorTest_FrameStateInfo_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorTest_FrameStateInfo_Test),
    pub Setup: unsafe fn(*mut CommonOperatorTest_FrameStateInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorTest_FrameStateInfo_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorTest_FrameStateInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorTest_FrameStateInfo_Test_vtable {
        destroy: CommonOperatorTest_FrameStateInfo_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorTest_FrameStateInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorTest_FrameStateInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorTest_FrameStateInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorTest::ctor(this as *mut CommonOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorTest_FrameStateInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function_info1 = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            frame_state_type::kUnoptimizedFunction,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let function_info2 = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            frame_state_type::kConstructInvokeStub,
            0,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let function_info3 = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            CommonOperatorTest::common(this as *mut CommonOperatorTest),
            frame_state_type::kUnoptimizedFunction,
            1,
            0,
            0,
            Handle::<SharedFunctionInfo>::new(),
            Handle::<BytecodeArray>::new(),
        );
        let state1 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::Ignore(), function_info1);
        let state2 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::Ignore(), function_info1);
        let state3 = FrameStateInfo::new(BytecodeOffset::new(2), OutputFrameStateCombine::Ignore(), function_info1);
        let state4 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::Ignore(), function_info2);
        let state5 = FrameStateInfo::new(BytecodeOffset::new(1), OutputFrameStateCombine::Ignore(), function_info3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FrameStateInfo_FrameStateInfo(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state2".as_ptr(),
                &raw const state1,
                &raw const state2,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        432,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_value(state1)".as_ptr(),
                c"hash_value(state2)".as_ptr(),
                &hash_value(&raw const state1),
                &hash_value(&raw const state2),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        433,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_FrameStateInfo_FrameStateInfo(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state3".as_ptr(),
                &raw const state1,
                &raw const state3,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_FrameStateInfo_FrameStateInfo(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state4".as_ptr(),
                &raw const state1,
                &raw const state4,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_FrameStateInfo_FrameStateInfo(
                &raw mut gtest_ar,
                c"state1".as_ptr(),
                c"state5".as_ptr(),
                &raw const state1,
                &raw const state5,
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_value(state1)".as_ptr(),
                c"hash_value(state5)".as_ptr(),
                &hash_value(&raw const state1),
                &hash_value(&raw const state5),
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
                        c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static CommonOperatorTest_FrameStateInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorTest_FrameStateInfo_Test_test_info_() {
    *CommonOperatorTest_FrameStateInfo_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_485a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FrameStateInfo".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_CommonOperatorTest(),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    412,
                ),
                SuiteApiResolver::<CommonOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/common-operator-unittest.cc".as_ptr(),
                    412,
                ),
                unique_ptr_485a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorTest_FrameStateInfo_Test>>(
                        TestFactoryImpl::<CommonOperatorTest_FrameStateInfo_Test>::internal_new_3c7a7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CommonOperatorTest_FrameStateInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorTest::dtor(this as *mut CommonOperatorTest); }
}
