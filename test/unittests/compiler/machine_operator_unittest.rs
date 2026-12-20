// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/machine-operator-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_085d, unique_ptr_9ea5, unique_ptr_dd56, unique_ptr_f7ca,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_016c, tuple_ce01, tuple_d5eb};
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::compiler::machine_operator::{
    LoadRepresentationOf, MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements,
    MachineOperatorBuilder_Flag, OptionalOperator, StoreRepresentation, StoreRepresentationOf, shift_kind,
};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kFullWriteBarrier, kNoWriteBarrier};
use crate::test_::unittests::copies::lib::tuple::{
    get_0_1598, get_0_9277, get_0_e22a, get_1_e0c7, get_1_f146, get_1_f588, make_tuple_1d46, make_tuple_5cff,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleBase_15f7, GetTypeId_MachineOptionalOperatorTest, GetTypeId_MachinePureOperatorTest,
    GetTypeId_TestWithZone,
};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest,
    WithParamInterface, WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    Combine_8b8e, Combine_a2e9, Combine_ba4a, ValuesIn_MachineRepresentation_array_ref, ValuesIn_MachineType_11,
    Values_WriteBarrierKind_0c2f,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder_18ad, CartesianProductHolder_7e77, CartesianProductHolder_be97, ParamGenerator,
    ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase, TestParamInfo,
    internal_DefaultParamName_T_384_a79d7, internal_ValueArray_a8cdf,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestWithParam_4707 {
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_WithParamInterface_0b51: WithParamInterface<tuple_d5eb>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestWithParam_vtable<T, U = MachineLoadOperatorTest> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub SetUp: unsafe fn(*mut U),
    pub TearDown: unsafe fn(*mut U),
    pub TestBody: unsafe fn(*mut U),
    pub Setup: unsafe fn(*mut U) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static MachineOperatorTestWithParam_4707_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTestWithParam_vtable<tuple_016c, MachineOperatorTestWithParam_4707>>,
    rt::VTable<WithParamInterface_vtable<tuple_d5eb>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOperatorTestWithParam_vtable::<tuple_016c, MachineOperatorTestWithParam_4707> {
            destroy: MachineOperatorTestWithParam_4707::dtor,
            delete: |p0| unsafe {
                MachineOperatorTestWithParam_4707::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineOperatorTestWithParam_4707, base_WithParamInterface_0b51) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_d5eb> {
            destroy: |p0| unsafe {
                MachineOperatorTestWithParam_4707::dtor(
                    (p0 as *mut u8).sub(offset_of!(MachineOperatorTestWithParam_4707, base_WithParamInterface_0b51))
                        as *mut MachineOperatorTestWithParam_4707,
                )
            },
            delete: |p0| unsafe {
                MachineOperatorTestWithParam_4707::dtor(
                    (p0 as *mut u8).sub(offset_of!(MachineOperatorTestWithParam_4707, base_WithParamInterface_0b51))
                        as *mut MachineOperatorTestWithParam_4707,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MachineOperatorTestWithParam_4707, base_WithParamInterface_0b51))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineOperatorTestWithParam_4707 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        (*this).base_WithParamInterface_0b51 = WithParamInterface::<tuple_d5eb>::testing_new_75e57();
        *(this as *mut *const rt::Table) =
            &raw const MachineOperatorTestWithParam_4707_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_0b51.vptr =
            &raw const MachineOperatorTestWithParam_4707_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<tuple_d5eb>::testing_dtor_ce820(&raw mut (*this).base_WithParamInterface_0b51);
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation {
        *get_0_1598(WithParamInterface::<tuple_d5eb>::testing_GetParam_9adea())
    }

    #[inline]
    pub unsafe fn GetParam(this: *const Self) -> *const tuple_016c {
        get_1_f588(WithParamInterface::<tuple_d5eb>::testing_GetParam_9adea())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest {
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_WithParamInterface_3ae1: WithParamInterface<tuple_ce01>,
}

pub static MachineLoadOperatorTest_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTestWithParam_vtable<MachineType>>,
    rt::VTable<WithParamInterface_vtable<tuple_ce01>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOperatorTestWithParam_vtable::<MachineType, MachineLoadOperatorTest> {
            destroy: MachineLoadOperatorTest::dtor,
            delete: |p0| unsafe {
                MachineLoadOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineLoadOperatorTest, base_WithParamInterface_3ae1) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ce01> {
            destroy: |p0| unsafe {
                MachineLoadOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(MachineLoadOperatorTest, base_WithParamInterface_3ae1))
                        as *mut MachineLoadOperatorTest,
                )
            },
            delete: |p0| unsafe {
                MachineLoadOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(MachineLoadOperatorTest, base_WithParamInterface_3ae1))
                        as *mut MachineLoadOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MachineLoadOperatorTest, base_WithParamInterface_3ae1))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineLoadOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        (*this).base_WithParamInterface_3ae1 = WithParamInterface::<tuple_ce01>::testing_new_582bb();
        *(this as *mut *const rt::Table) = &raw const MachineLoadOperatorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_3ae1.vptr =
            &raw const MachineLoadOperatorTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<tuple_ce01>::testing_dtor_1a074(&raw mut (*this).base_WithParamInterface_3ae1);
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation {
        *get_0_9277(WithParamInterface::<tuple_ce01>::testing_GetParam_ab83f())
    }

    #[inline]
    pub unsafe fn GetParam(this: *const Self) -> *const MachineType {
        get_1_e0c7(WithParamInterface::<tuple_ce01>::testing_GetParam_ab83f())
    }
}

pub static kMachineReps: rt::Const<[MachineRepresentation; 2]> =
    rt::Const::new([machine_representation::kWord32, machine_representation::kWord64]);

pub static kMachineTypesForAccess: rt::Const<[MachineType; 11]> = rt::Const::new([
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 },
    MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny },
]);

pub static kRepresentationsForStore: rt::Const<[MachineRepresentation; 7]> = rt::Const::new([
    machine_representation::kFloat32,
    machine_representation::kFloat64,
    machine_representation::kWord8,
    machine_representation::kWord16,
    machine_representation::kWord32,
    machine_representation::kWord64,
    machine_representation::kTagged,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_InstancesAreGloballyShared_Test {
    pub base: MachineLoadOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_InstancesAreGloballyShared_Test_vtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test),
    pub delete: unsafe fn(*mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test),
    pub SetUp: unsafe fn(*mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test),
    pub TearDown: unsafe fn(*mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test),
    pub TestBody: unsafe fn(*mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test),
    pub Setup: unsafe fn(
        *mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineLoadOperatorTest_InstancesAreGloballyShared_Test_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTest_InstancesAreGloballyShared_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_ce01>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineLoadOperatorTest_InstancesAreGloballyShared_Test_vtable {
            destroy: MachineLoadOperatorTest_InstancesAreGloballyShared_Test::dtor,
            delete: |p0| unsafe {
                MachineLoadOperatorTest_InstancesAreGloballyShared_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MachineLoadOperatorTest_InstancesAreGloballyShared_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineLoadOperatorTest_InstancesAreGloballyShared_Test,
            base.base_WithParamInterface_3ae1
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ce01> {
            destroy: |p0| unsafe {
                MachineLoadOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_3ae1
                ))
                    as *mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test)
            },
            delete: |p0| unsafe {
                MachineLoadOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_3ae1
                ))
                    as *mut MachineLoadOperatorTest_InstancesAreGloballyShared_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTest_InstancesAreGloballyShared_Test,
                    base.base_WithParamInterface_3ae1
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineLoadOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, tuple_ce01>::AddTestPattern_TestMetaFactoryBase_b3f4_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineLoadOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineLoadOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 57);
                t_2.live()
            }), c"MachineLoadOperatorTest".as_ptr(), c"InstancesAreGloballyShared".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_ce01>>()) as *mut TestMetaFactory<Self, tuple_ce01>, TestMetaFactory::<Self, tuple_ce01>::internal_new_c70e7()) as *mut TestMetaFactoryBase<tuple_ce01>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 57);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineLoadOperatorTest::ctor(this as *mut MachineLoadOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineLoadOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_3ae1.vptr =
            &raw const MachineLoadOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine1, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineLoadOperatorTest::representation(this as *const MachineLoadOperatorTest),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        rt::local!(machine2, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineLoadOperatorTest::representation(this as *const MachineLoadOperatorTest),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine1.Load(GetParam())".as_ptr(),
                c"machine2.Load(GetParam())".as_ptr(),
                &MachineOperatorBuilder::Load(
                    machine1,
                    *MachineLoadOperatorTest::GetParam(this as *const MachineLoadOperatorTest),
                ),
                &MachineOperatorBuilder::Load(
                    machine2,
                    *MachineLoadOperatorTest::GetParam(this as *const MachineLoadOperatorTest),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MachineLoadOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineLoadOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_() {
    *MachineLoadOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_.p() =
        MachineLoadOperatorTest_InstancesAreGloballyShared_Test::AddToRegistry();
}

impl MachineLoadOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineLoadOperatorTest::dtor(this as *mut MachineLoadOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test {
    pub base: MachineLoadOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test),
    pub delete: unsafe fn(*mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test),
    pub SetUp: unsafe fn(*mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TearDown: unsafe fn(*mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TestBody: unsafe fn(*mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test),
    pub Setup: unsafe fn(
        *mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_ce01>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
            destroy: MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test::dtor,
            delete: |p0| unsafe {
                MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test,
            base.base_WithParamInterface_3ae1
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ce01> {
            destroy: |p0| unsafe {
                MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_3ae1
                ))
                    as *mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test)
            },
            delete: |p0| unsafe {
                MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_3ae1
                ))
                    as *mut MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base_WithParamInterface_3ae1
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, tuple_ce01>::AddTestPattern_TestMetaFactoryBase_b3f4_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineLoadOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineLoadOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 64);
                t_2.live()
            }), c"MachineLoadOperatorTest".as_ptr(), c"NumberOfInputsAndOutputs".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_ce01>>()) as *mut TestMetaFactory<Self, tuple_ce01>, TestMetaFactory::<Self, tuple_ce01>::internal_new_64783()) as *mut TestMetaFactoryBase<tuple_ce01>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 64);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineLoadOperatorTest::ctor(this as *mut MachineLoadOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_3ae1.vptr =
            &raw const MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineLoadOperatorTest::representation(this as *const MachineLoadOperatorTest),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        let op = MachineOperatorBuilder::Load(
            machine,
            *MachineLoadOperatorTest::GetParam(this as *const MachineLoadOperatorTest),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &2,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        68,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        69,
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
                c"1".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &1,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        70,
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
                c"4".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &4,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        71,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        73,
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
                c"op->EffectOutputCount()".as_ptr(),
                &1,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        74,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_() {
    *MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_.p() =
        MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test::AddToRegistry();
}

impl MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineLoadOperatorTest::dtor(this as *mut MachineLoadOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_OpcodeIsCorrect_Test {
    pub base: MachineLoadOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_OpcodeIsCorrect_Test_vtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTest_OpcodeIsCorrect_Test),
    pub delete: unsafe fn(*mut MachineLoadOperatorTest_OpcodeIsCorrect_Test),
    pub SetUp: unsafe fn(*mut MachineLoadOperatorTest_OpcodeIsCorrect_Test),
    pub TearDown: unsafe fn(*mut MachineLoadOperatorTest_OpcodeIsCorrect_Test),
    pub TestBody: unsafe fn(*mut MachineLoadOperatorTest_OpcodeIsCorrect_Test),
    pub Setup: unsafe fn(*mut MachineLoadOperatorTest_OpcodeIsCorrect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineLoadOperatorTest_OpcodeIsCorrect_Test_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTest_OpcodeIsCorrect_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_ce01>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MachineLoadOperatorTest_OpcodeIsCorrect_Test_vtable {
                destroy: MachineLoadOperatorTest_OpcodeIsCorrect_Test::dtor,
                delete: |p0| unsafe {
                    MachineLoadOperatorTest_OpcodeIsCorrect_Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                TestBody: MachineLoadOperatorTest_OpcodeIsCorrect_Test::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MachineLoadOperatorTest_OpcodeIsCorrect_Test, base.base_WithParamInterface_3ae1)
                as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface_vtable::<tuple_ce01> {
                destroy: |p0| unsafe {
                    MachineLoadOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        MachineLoadOperatorTest_OpcodeIsCorrect_Test,
                        base.base_WithParamInterface_3ae1
                    ))
                        as *mut MachineLoadOperatorTest_OpcodeIsCorrect_Test)
                },
                delete: |p0| unsafe {
                    MachineLoadOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        MachineLoadOperatorTest_OpcodeIsCorrect_Test,
                        base.base_WithParamInterface_3ae1
                    ))
                        as *mut MachineLoadOperatorTest_OpcodeIsCorrect_Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        MachineLoadOperatorTest_OpcodeIsCorrect_Test,
                        base.base_WithParamInterface_3ae1
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

impl MachineLoadOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, tuple_ce01>::AddTestPattern_TestMetaFactoryBase_b3f4_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineLoadOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineLoadOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 79);
                t_2.live()
            }), c"MachineLoadOperatorTest".as_ptr(), c"OpcodeIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_ce01>>()) as *mut TestMetaFactory<Self, tuple_ce01>, TestMetaFactory::<Self, tuple_ce01>::internal_new_8b347()) as *mut TestMetaFactoryBase<tuple_ce01>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 79);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineLoadOperatorTest::ctor(this as *mut MachineLoadOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineLoadOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_3ae1.vptr =
            &raw const MachineLoadOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineLoadOperatorTest::representation(this as *const MachineLoadOperatorTest),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_u16(
                &raw mut gtest_ar,
                c"IrOpcode::kLoad".as_ptr(),
                c"machine.Load(GetParam())->opcode()".as_ptr(),
                &IrOpcode::kLoad,
                &Operator::opcode(MachineOperatorBuilder::Load(
                    machine,
                    *MachineLoadOperatorTest::GetParam(this as *const MachineLoadOperatorTest),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MachineLoadOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineLoadOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_() {
    *MachineLoadOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_.p() =
        MachineLoadOperatorTest_OpcodeIsCorrect_Test::AddToRegistry();
}

impl MachineLoadOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineLoadOperatorTest::dtor(this as *mut MachineLoadOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_ParameterIsCorrect_Test {
    pub base: MachineLoadOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTest_ParameterIsCorrect_Test_vtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTest_ParameterIsCorrect_Test),
    pub delete: unsafe fn(*mut MachineLoadOperatorTest_ParameterIsCorrect_Test),
    pub SetUp: unsafe fn(*mut MachineLoadOperatorTest_ParameterIsCorrect_Test),
    pub TearDown: unsafe fn(*mut MachineLoadOperatorTest_ParameterIsCorrect_Test),
    pub TestBody: unsafe fn(*mut MachineLoadOperatorTest_ParameterIsCorrect_Test),
    pub Setup:
        unsafe fn(*mut MachineLoadOperatorTest_ParameterIsCorrect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineLoadOperatorTest_ParameterIsCorrect_Test_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTest_ParameterIsCorrect_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_ce01>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MachineLoadOperatorTest_ParameterIsCorrect_Test_vtable {
                destroy: MachineLoadOperatorTest_ParameterIsCorrect_Test::dtor,
                delete: |p0| unsafe {
                    MachineLoadOperatorTest_ParameterIsCorrect_Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                TestBody: MachineLoadOperatorTest_ParameterIsCorrect_Test::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                MachineLoadOperatorTest_ParameterIsCorrect_Test,
                base.base_WithParamInterface_3ae1
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface_vtable::<tuple_ce01> {
                destroy: |p0| unsafe {
                    MachineLoadOperatorTest_ParameterIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        MachineLoadOperatorTest_ParameterIsCorrect_Test,
                        base.base_WithParamInterface_3ae1
                    ))
                        as *mut MachineLoadOperatorTest_ParameterIsCorrect_Test)
                },
                delete: |p0| unsafe {
                    MachineLoadOperatorTest_ParameterIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        MachineLoadOperatorTest_ParameterIsCorrect_Test,
                        base.base_WithParamInterface_3ae1
                    ))
                        as *mut MachineLoadOperatorTest_ParameterIsCorrect_Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        MachineLoadOperatorTest_ParameterIsCorrect_Test,
                        base.base_WithParamInterface_3ae1
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

impl MachineLoadOperatorTest_ParameterIsCorrect_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, tuple_ce01>::AddTestPattern_TestMetaFactoryBase_b3f4_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineLoadOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineLoadOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 85);
                t_2.live()
            }), c"MachineLoadOperatorTest".as_ptr(), c"ParameterIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_ce01>>()) as *mut TestMetaFactory<Self, tuple_ce01>, TestMetaFactory::<Self, tuple_ce01>::internal_new_c7bad()) as *mut TestMetaFactoryBase<tuple_ce01>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 85);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineLoadOperatorTest::ctor(this as *mut MachineLoadOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineLoadOperatorTest_ParameterIsCorrect_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_3ae1.vptr =
            &raw const MachineLoadOperatorTest_ParameterIsCorrect_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineLoadOperatorTest::representation(this as *const MachineLoadOperatorTest),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MachineType_MachineType(
                &raw mut gtest_ar,
                c"GetParam()".as_ptr(),
                c"LoadRepresentationOf(machine.Load(GetParam()))".as_ptr(),
                MachineLoadOperatorTest::GetParam(this as *const MachineLoadOperatorTest),
                &LoadRepresentationOf(MachineOperatorBuilder::Load(
                    machine,
                    *MachineLoadOperatorTest::GetParam(this as *const MachineLoadOperatorTest),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MachineLoadOperatorTest_ParameterIsCorrect_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineLoadOperatorTest_ParameterIsCorrect_Test_gtest_registering_dummy_() {
    *MachineLoadOperatorTest_ParameterIsCorrect_Test_gtest_registering_dummy_.p() =
        MachineLoadOperatorTest_ParameterIsCorrect_Test::AddToRegistry();
}

impl MachineLoadOperatorTest_ParameterIsCorrect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineLoadOperatorTest::dtor(this as *mut MachineLoadOperatorTest); }
}

pub unsafe fn gtest_MachineOperatorTestMachineLoadOperatorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<tuple_ce01>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<CartesianProductHolder_be97>);
        {
            rt::temp!(t_2, ParamGenerator<u8>);
            rt::temp!(t_3, ParamGenerator<MachineType>);
            rt::temp!(t_1, CartesianProductHolder_be97);
            Combine_ba4a(
                t_1.p(),
                {
                    ValuesIn_MachineRepresentation_array_ref::<2>(t_2.p(), kMachineReps.p());
                    t_2.live()
                },
                {
                    ValuesIn_MachineType_11(t_3.p(), kMachineTypesForAccess.p());
                    t_3.live()
                },
            );
            make_tuple_1d46(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_a79d7::<tuple_ce01>(ret, *info);
}

pub unsafe fn gtest_MachineOperatorTestMachineLoadOperatorTest_EvalGenerator_(ret: *mut ParamGenerator<tuple_ce01>) {
    {
        rt::temp!(t_2, ParamGenerator<u8>);
        rt::temp!(t_3, ParamGenerator<MachineType>);
        rt::temp!(t_1, CartesianProductHolder_be97);
        Combine_ba4a(
            t_1.p(),
            {
                ValuesIn_MachineRepresentation_array_ref::<2>(t_2.p(), kMachineReps.p());
                t_2.live()
            },
            {
                ValuesIn_MachineType_11(t_3.p(), kMachineTypesForAccess.p());
                t_3.live()
            },
        );
        CartesianProductHolder_be97::to_ParamGenerator_a254_b891(ret, t_1.live());
    }
}

pub static gtest_MachineOperatorTestMachineLoadOperatorTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_MachineOperatorTestMachineLoadOperatorTest_dummy_() {
    *gtest_MachineOperatorTestMachineLoadOperatorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, tuple_ce01>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineLoadOperatorTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"MachineLoadOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        93,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"MachineOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_MachineOperatorTestMachineLoadOperatorTest_EvalGenerator_),
            Some(gtest_MachineOperatorTestMachineLoadOperatorTest_EvalGenerateName_),
            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
            93,
        )
    };
}

// -----------------------------------------------------------------------------
// Store operator.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest {
    pub base: MachineOperatorTestWithParam_4707,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_vtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTest),
    pub delete: unsafe fn(*mut MachineStoreOperatorTest),
    pub SetUp: unsafe fn(*mut MachineStoreOperatorTest),
    pub TearDown: unsafe fn(*mut MachineStoreOperatorTest),
    pub TestBody: unsafe fn(*mut MachineStoreOperatorTest),
    pub Setup: unsafe fn(*mut MachineStoreOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineStoreOperatorTest_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTest_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_d5eb>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTest_vtable {
            destroy: MachineStoreOperatorTest::dtor,
            delete: |p0| unsafe {
                MachineStoreOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineStoreOperatorTest, base.base_WithParamInterface_0b51) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_d5eb> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(MachineStoreOperatorTest, base.base_WithParamInterface_0b51))
                        as *mut MachineStoreOperatorTest,
                )
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(MachineStoreOperatorTest, base.base_WithParamInterface_0b51))
                        as *mut MachineStoreOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MachineStoreOperatorTest, base.base_WithParamInterface_0b51))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineStoreOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOperatorTestWithParam_4707::ctor(this as *mut MachineOperatorTestWithParam_4707);
        *(this as *mut *const rt::Table) = &raw const MachineStoreOperatorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_0b51.vptr =
            &raw const MachineStoreOperatorTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOperatorTestWithParam_4707::dtor(this as *mut MachineOperatorTestWithParam_4707);
    }

    #[inline]
    pub unsafe fn GetParam(this: *const Self) -> StoreRepresentation {
        StoreRepresentation::new(
            *get_0_e22a(MachineOperatorTestWithParam_4707::GetParam(this as *const MachineOperatorTestWithParam_4707)),
            *get_1_f146(MachineOperatorTestWithParam_4707::GetParam(this as *const MachineOperatorTestWithParam_4707)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_InstancesAreGloballyShared_Test {
    pub base: MachineStoreOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_InstancesAreGloballyShared_Test_vtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test),
    pub delete: unsafe fn(*mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test),
    pub SetUp: unsafe fn(*mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test),
    pub TearDown: unsafe fn(*mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test),
    pub TestBody: unsafe fn(*mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test),
    pub Setup: unsafe fn(
        *mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineStoreOperatorTest_InstancesAreGloballyShared_Test_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTest_InstancesAreGloballyShared_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_d5eb>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTest_InstancesAreGloballyShared_Test_vtable {
            destroy: MachineStoreOperatorTest_InstancesAreGloballyShared_Test::dtor,
            delete: |p0| unsafe {
                MachineStoreOperatorTest_InstancesAreGloballyShared_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MachineStoreOperatorTest_InstancesAreGloballyShared_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineStoreOperatorTest_InstancesAreGloballyShared_Test,
            base.base.base_WithParamInterface_0b51
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_d5eb> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_InstancesAreGloballyShared_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test)
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTest_InstancesAreGloballyShared_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_InstancesAreGloballyShared_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_InstancesAreGloballyShared_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_InstancesAreGloballyShared_Test,
                    base.base.base_WithParamInterface_0b51
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineStoreOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineStoreOperatorTest, tuple_d5eb>::AddTestPattern_TestMetaFactoryBase_2f50_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineStoreOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 115);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"InstancesAreGloballyShared".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_d5eb>>()) as *mut TestMetaFactory<Self, tuple_d5eb>, TestMetaFactory::<Self, tuple_d5eb>::internal_new_ebcb7()) as *mut TestMetaFactoryBase<tuple_d5eb>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 115);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineStoreOperatorTest::ctor(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineStoreOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_0b51.vptr =
            &raw const MachineStoreOperatorTest_InstancesAreGloballyShared_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine1, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineOperatorTestWithParam_4707::representation(this as *const MachineOperatorTestWithParam_4707),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        rt::local!(machine2, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineOperatorTestWithParam_4707::representation(this as *const MachineOperatorTestWithParam_4707),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine1.Store(GetParam())".as_ptr(),
                c"machine2.Store(GetParam())".as_ptr(),
                &MachineOperatorBuilder::Store(
                    machine1,
                    MachineStoreOperatorTest::GetParam(this as *const MachineStoreOperatorTest),
                ),
                &MachineOperatorBuilder::Store(
                    machine2,
                    MachineStoreOperatorTest::GetParam(this as *const MachineStoreOperatorTest),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MachineStoreOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineStoreOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_() {
    *MachineStoreOperatorTest_InstancesAreGloballyShared_Test_gtest_registering_dummy_.p() =
        MachineStoreOperatorTest_InstancesAreGloballyShared_Test::AddToRegistry();
}

impl MachineStoreOperatorTest_InstancesAreGloballyShared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineStoreOperatorTest::dtor(this as *mut MachineStoreOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test {
    pub base: MachineStoreOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test),
    pub delete: unsafe fn(*mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test),
    pub SetUp: unsafe fn(*mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TearDown: unsafe fn(*mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test),
    pub TestBody: unsafe fn(*mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test),
    pub Setup: unsafe fn(
        *mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_d5eb>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_vtable {
            destroy: MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test::dtor,
            delete: |p0| unsafe {
                MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test,
            base.base.base_WithParamInterface_0b51
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_d5eb> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test)
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test,
                    base.base.base_WithParamInterface_0b51
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineStoreOperatorTest, tuple_d5eb>::AddTestPattern_TestMetaFactoryBase_2f50_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineStoreOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 122);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"NumberOfInputsAndOutputs".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_d5eb>>()) as *mut TestMetaFactory<Self, tuple_d5eb>, TestMetaFactory::<Self, tuple_d5eb>::internal_new_613d7()) as *mut TestMetaFactoryBase<tuple_d5eb>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 122);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineStoreOperatorTest::ctor(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_0b51.vptr =
            &raw const MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineOperatorTestWithParam_4707::representation(this as *const MachineOperatorTestWithParam_4707),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        let op = MachineOperatorBuilder::Store(
            machine,
            MachineStoreOperatorTest::GetParam(this as *const MachineStoreOperatorTest),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"op->ValueInputCount()".as_ptr(),
                &3,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        126,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        127,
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
                c"1".as_ptr(),
                c"op->ControlInputCount()".as_ptr(),
                &1,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        128,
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
                c"5".as_ptr(),
                c"OperatorProperties::GetTotalInputCount(op)".as_ptr(),
                &5,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        129,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        131,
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
                c"op->EffectOutputCount()".as_ptr(),
                &1,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        132,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_() {
    *MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test_gtest_registering_dummy_.p() =
        MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test::AddToRegistry();
}

impl MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineStoreOperatorTest::dtor(this as *mut MachineStoreOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_OpcodeIsCorrect_Test {
    pub base: MachineStoreOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_OpcodeIsCorrect_Test_vtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTest_OpcodeIsCorrect_Test),
    pub delete: unsafe fn(*mut MachineStoreOperatorTest_OpcodeIsCorrect_Test),
    pub SetUp: unsafe fn(*mut MachineStoreOperatorTest_OpcodeIsCorrect_Test),
    pub TearDown: unsafe fn(*mut MachineStoreOperatorTest_OpcodeIsCorrect_Test),
    pub TestBody: unsafe fn(*mut MachineStoreOperatorTest_OpcodeIsCorrect_Test),
    pub Setup: unsafe fn(*mut MachineStoreOperatorTest_OpcodeIsCorrect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineStoreOperatorTest_OpcodeIsCorrect_Test_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTest_OpcodeIsCorrect_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_d5eb>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTest_OpcodeIsCorrect_Test_vtable {
            destroy: MachineStoreOperatorTest_OpcodeIsCorrect_Test::dtor,
            delete: |p0| unsafe {
                MachineStoreOperatorTest_OpcodeIsCorrect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MachineStoreOperatorTest_OpcodeIsCorrect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineStoreOperatorTest_OpcodeIsCorrect_Test,
            base.base.base_WithParamInterface_0b51
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_d5eb> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_OpcodeIsCorrect_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_OpcodeIsCorrect_Test)
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTest_OpcodeIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_OpcodeIsCorrect_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_OpcodeIsCorrect_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_OpcodeIsCorrect_Test,
                    base.base.base_WithParamInterface_0b51
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineStoreOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineStoreOperatorTest, tuple_d5eb>::AddTestPattern_TestMetaFactoryBase_2f50_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineStoreOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 137);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"OpcodeIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_d5eb>>()) as *mut TestMetaFactory<Self, tuple_d5eb>, TestMetaFactory::<Self, tuple_d5eb>::internal_new_8e89a()) as *mut TestMetaFactoryBase<tuple_d5eb>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 137);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineStoreOperatorTest::ctor(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineStoreOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_0b51.vptr =
            &raw const MachineStoreOperatorTest_OpcodeIsCorrect_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineOperatorTestWithParam_4707::representation(this as *const MachineOperatorTestWithParam_4707),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_u16(
                &raw mut gtest_ar,
                c"IrOpcode::kStore".as_ptr(),
                c"machine.Store(GetParam())->opcode()".as_ptr(),
                &IrOpcode::kStore,
                &Operator::opcode(MachineOperatorBuilder::Store(
                    machine,
                    MachineStoreOperatorTest::GetParam(this as *const MachineStoreOperatorTest),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MachineStoreOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineStoreOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_() {
    *MachineStoreOperatorTest_OpcodeIsCorrect_Test_gtest_registering_dummy_.p() =
        MachineStoreOperatorTest_OpcodeIsCorrect_Test::AddToRegistry();
}

impl MachineStoreOperatorTest_OpcodeIsCorrect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineStoreOperatorTest::dtor(this as *mut MachineStoreOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_ParameterIsCorrect_Test {
    pub base: MachineStoreOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest_ParameterIsCorrect_Test_vtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTest_ParameterIsCorrect_Test),
    pub delete: unsafe fn(*mut MachineStoreOperatorTest_ParameterIsCorrect_Test),
    pub SetUp: unsafe fn(*mut MachineStoreOperatorTest_ParameterIsCorrect_Test),
    pub TearDown: unsafe fn(*mut MachineStoreOperatorTest_ParameterIsCorrect_Test),
    pub TestBody: unsafe fn(*mut MachineStoreOperatorTest_ParameterIsCorrect_Test),
    pub Setup:
        unsafe fn(*mut MachineStoreOperatorTest_ParameterIsCorrect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineStoreOperatorTest_ParameterIsCorrect_Test_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTest_ParameterIsCorrect_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_d5eb>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTest_ParameterIsCorrect_Test_vtable {
            destroy: MachineStoreOperatorTest_ParameterIsCorrect_Test::dtor,
            delete: |p0| unsafe {
                MachineStoreOperatorTest_ParameterIsCorrect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MachineStoreOperatorTest_ParameterIsCorrect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineStoreOperatorTest_ParameterIsCorrect_Test,
            base.base.base_WithParamInterface_0b51
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_d5eb> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTest_ParameterIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_ParameterIsCorrect_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_ParameterIsCorrect_Test)
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTest_ParameterIsCorrect_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_ParameterIsCorrect_Test,
                    base.base.base_WithParamInterface_0b51
                ))
                    as *mut MachineStoreOperatorTest_ParameterIsCorrect_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTest_ParameterIsCorrect_Test,
                    base.base.base_WithParamInterface_0b51
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl MachineStoreOperatorTest_ParameterIsCorrect_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<MachineStoreOperatorTest, tuple_d5eb>::AddTestPattern_TestMetaFactoryBase_2f50_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineStoreOperatorTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 143);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"ParameterIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_d5eb>>()) as *mut TestMetaFactory<Self, tuple_d5eb>, TestMetaFactory::<Self, tuple_d5eb>::internal_new_5c816()) as *mut TestMetaFactoryBase<tuple_d5eb>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 143);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineStoreOperatorTest::ctor(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineStoreOperatorTest_ParameterIsCorrect_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_0b51.vptr =
            &raw const MachineStoreOperatorTest_ParameterIsCorrect_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            MachineOperatorTestWithParam_4707::representation(this as *const MachineOperatorTestWithParam_4707),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ddd9(
                &raw mut gtest_ar,
                c"GetParam()".as_ptr(),
                c"StoreRepresentationOf(machine.Store(GetParam()))".as_ptr(),
                &MachineStoreOperatorTest::GetParam(this as *const MachineStoreOperatorTest),
                StoreRepresentationOf(MachineOperatorBuilder::Store(
                    machine,
                    MachineStoreOperatorTest::GetParam(this as *const MachineStoreOperatorTest),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MachineStoreOperatorTest_ParameterIsCorrect_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MachineStoreOperatorTest_ParameterIsCorrect_Test_gtest_registering_dummy_() {
    *MachineStoreOperatorTest_ParameterIsCorrect_Test_gtest_registering_dummy_.p() =
        MachineStoreOperatorTest_ParameterIsCorrect_Test::AddToRegistry();
}

impl MachineStoreOperatorTest_ParameterIsCorrect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineStoreOperatorTest::dtor(this as *mut MachineStoreOperatorTest); }
}

pub unsafe fn gtest_MachineOperatorTestMachineStoreOperatorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<tuple_d5eb>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<CartesianProductHolder_18ad>);
        {
            rt::temp!(t_2, ParamGenerator<u8>);
            rt::temp!(t_4, ParamGenerator<u8>);
            let mut t_5 = rt::room!(internal_ValueArray_a8cdf<WriteBarrierKind, FlatTupleBase_15f7>);
            rt::temp!(t_3, CartesianProductHolder_7e77);
            rt::temp!(t_1, CartesianProductHolder_18ad);
            Combine_8b8e(
                t_1.p(),
                {
                    ValuesIn_MachineRepresentation_array_ref::<2>(t_2.p(), kMachineReps.p());
                    t_2.live()
                },
                {
                    Combine_a2e9(
                        t_3.p(),
                        {
                            ValuesIn_MachineRepresentation_array_ref::<7>(t_4.p(), kRepresentationsForStore.p());
                            t_4.live()
                        },
                        {
                            t_5 = Values_WriteBarrierKind_0c2f(kNoWriteBarrier, kFullWriteBarrier);
                            &raw const t_5
                        },
                    );
                    t_3.live()
                },
            );
            make_tuple_5cff(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_a79d7::<tuple_d5eb>(ret, *info);
}

pub unsafe fn gtest_MachineOperatorTestMachineStoreOperatorTest_EvalGenerator_(ret: *mut ParamGenerator<tuple_d5eb>) {
    {
        rt::temp!(t_2, ParamGenerator<u8>);
        rt::temp!(t_4, ParamGenerator<u8>);
        let mut t_5 = rt::room!(internal_ValueArray_a8cdf<WriteBarrierKind, FlatTupleBase_15f7>);
        rt::temp!(t_3, CartesianProductHolder_7e77);
        rt::temp!(t_1, CartesianProductHolder_18ad);
        Combine_8b8e(
            t_1.p(),
            {
                ValuesIn_MachineRepresentation_array_ref::<2>(t_2.p(), kMachineReps.p());
                t_2.live()
            },
            {
                Combine_a2e9(
                    t_3.p(),
                    {
                        ValuesIn_MachineRepresentation_array_ref::<7>(t_4.p(), kRepresentationsForStore.p());
                        t_4.live()
                    },
                    {
                        t_5 = Values_WriteBarrierKind_0c2f(kNoWriteBarrier, kFullWriteBarrier);
                        &raw const t_5
                    },
                );
                t_3.live()
            },
        );
        CartesianProductHolder_18ad::to_ParamGenerator_e805_8d6a(ret, t_1.live());
    }
}

pub static gtest_MachineOperatorTestMachineStoreOperatorTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_MachineOperatorTestMachineStoreOperatorTest_dummy_() {
    *gtest_MachineOperatorTestMachineStoreOperatorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<MachineStoreOperatorTest, tuple_d5eb>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MachineStoreOperatorTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"MachineStoreOperatorTest".as_ptr(),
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
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        154,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"MachineOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_MachineOperatorTestMachineStoreOperatorTest_EvalGenerator_),
            Some(gtest_MachineOperatorTestMachineStoreOperatorTest_EvalGenerateName_),
            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
            154,
        )
    };
}

// -----------------------------------------------------------------------------
// Pure operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PureOperator {
    pub constructor: rt::MemberFn,
    pub constructor_name: *const i8,
    pub value_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
}

pub unsafe fn op_shl(os: *mut ostream, pop: *const PureOperator) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, (*pop).constructor_name)
}

pub static kPureOperators: rt::Const<[PureOperator; 76]> = rt::Const::new([
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32And as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32And".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Or as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Or".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Xor as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Xor".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Shl as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Shl".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Shr as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Shr".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Sar as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Sar".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Ror as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Ror".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Clz as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Clz".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64And as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64And".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Or as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Or".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Xor as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Xor".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Shl as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Shl".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Shr as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Shr".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Sar as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Sar".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Ror as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Ror".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64RorLowerable as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64RorLowerable".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32Add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32Sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32Mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32MulHigh as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32MulHigh".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32Div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint32Div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32Mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint32Mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32LessThan as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int32LessThanOrEqual as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint32LessThan as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint32LessThanOrEqual as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int64Add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int64Sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int64Mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int64Div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint64Div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int64Mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint64Mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int64LessThan as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Int64LessThanOrEqual as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint64LessThan as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Uint64LessThanOrEqual as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::ChangeFloat32ToFloat64 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeFloat32ToFloat64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::ChangeFloat64ToInt32 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeFloat64ToInt32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::ChangeFloat64ToUint32 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeFloat64ToUint32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::ChangeInt32ToInt64 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeInt32ToInt64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::ChangeUint32ToFloat64 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeUint32ToFloat64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::ChangeUint32ToUint64 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeUint32ToUint64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::TruncateFloat64ToFloat32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"TruncateFloat64ToFloat32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::TruncateInt64ToInt32 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"TruncateInt64ToInt32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Abs as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Abs".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Sqrt as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Sqrt".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32LessThan as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32LessThanOrEqual as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Neg as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Neg".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Abs as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Abs".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Sqrt as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Sqrt".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Max as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Max".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Min as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Min".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64LessThan as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64LessThanOrEqual as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64ExtractLowWord32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64ExtractLowWord32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64ExtractHighWord32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64ExtractHighWord32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64InsertLowWord32 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64InsertLowWord32".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64InsertHighWord32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64InsertHighWord32".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Neg as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Neg".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTest_vtable {
    pub destroy: unsafe fn(*mut MachinePureOperatorTest),
    pub delete: unsafe fn(*mut MachinePureOperatorTest),
    pub SetUp: unsafe fn(*mut MachinePureOperatorTest),
    pub TearDown: unsafe fn(*mut MachinePureOperatorTest),
    pub TestBody: unsafe fn(*mut MachinePureOperatorTest),
    pub Setup: unsafe fn(*mut MachinePureOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachinePureOperatorTest_VTABLE: rt::Const<(rt::VTable<MachinePureOperatorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachinePureOperatorTest_vtable {
            destroy: MachinePureOperatorTest::dtor,
            delete: |p0| unsafe {
                MachinePureOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MachinePureOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const MachinePureOperatorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTest_PureOperators_Test {
    pub base: MachinePureOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTest_PureOperators_Test_vtable {
    pub destroy: unsafe fn(*mut MachinePureOperatorTest_PureOperators_Test),
    pub delete: unsafe fn(*mut MachinePureOperatorTest_PureOperators_Test),
    pub SetUp: unsafe fn(*mut MachinePureOperatorTest_PureOperators_Test),
    pub TearDown: unsafe fn(*mut MachinePureOperatorTest_PureOperators_Test),
    pub TestBody: unsafe fn(*mut MachinePureOperatorTest_PureOperators_Test),
    pub Setup: unsafe fn(*mut MachinePureOperatorTest_PureOperators_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachinePureOperatorTest_PureOperators_Test_VTABLE: rt::Const<(
    rt::VTable<MachinePureOperatorTest_PureOperators_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachinePureOperatorTest_PureOperators_Test_vtable {
        destroy: MachinePureOperatorTest_PureOperators_Test::dtor,
        delete: |p0| unsafe {
            MachinePureOperatorTest_PureOperators_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MachinePureOperatorTest_PureOperators_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachinePureOperatorTest_PureOperators_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachinePureOperatorTest::ctor(this as *mut MachinePureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachinePureOperatorTest_PureOperators_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for machine_rep1 in rt::values_in(kMachineReps.p()) {
            let mut machine_rep1_done = false;
            while !machine_rep1_done {
                {
                    rt::local!(gtest_trace_266, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_266,
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            266,
                            Message::op_shl_MachineRepresentation(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<13>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"machine_rep1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                machine_rep1,
                            ),
                        );
                    }
                    let _gtest_trace_266 = rt::guard(gtest_trace_266);
                    while !machine_rep1_done {
                        {
                            rt::local!(machine1, MachineOperatorBuilder);
                            MachineOperatorBuilder::ctor(
                                machine1,
                                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                                ),
                                machine_rep1,
                                MachineOperatorBuilder::kNoFlags,
                                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                            );
                            for machine_rep2 in rt::values_in(kMachineReps.p()) {
                                let mut machine_rep2_done = false;
                                while !machine_rep2_done {
                                    {
                                        rt::local!(gtest_trace_268, ScopedTrace);
                                        {
                                            rt::temp!(t_2, Message);
                                            ScopedTrace::ctor_Message(
                                                gtest_trace_268,
                                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                                268,
                                                Message::op_shl_MachineRepresentation(
                                                    Message::op_shl_i8_array_ref::<4>(
                                                        Message::op_shl_i8_array_ref::<13>(
                                                            {
                                                                Message::ctor(t_2.p());
                                                                t_2.live()
                                                            },
                                                            rt::literal(b"machine_rep2\0"),
                                                        ),
                                                        rt::literal(b" = \0"),
                                                    ),
                                                    machine_rep2,
                                                ),
                                            );
                                        }
                                        let _gtest_trace_268 = rt::guard(gtest_trace_268);
                                        while !machine_rep2_done {
                                            {
                                                rt::local!(machine2, MachineOperatorBuilder);
                                                MachineOperatorBuilder::ctor(machine2, WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>), machine_rep2, MachineOperatorBuilder::kNoFlags, MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport());
                                                for pop in rt::values_in(kPureOperators.p()) {
                                                    let mut pop_done = false;
                                                    while !pop_done {
                                                        {
                                                            rt::local!(gtest_trace_270, ScopedTrace);
                                                            {
                                                                rt::temp!(t_3, Message);
                                                                ScopedTrace::ctor_Message(gtest_trace_270, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 270, Message::op_shl_PureOperator(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<4>({
                                                                    Message::ctor(t_3.p());
                                                                    t_3.live()
                                                                }, rt::literal(b"pop\0")), rt::literal(b" = \0")), &raw const pop));
                                                            }
                                                            let _gtest_trace_270 = rt::guard(gtest_trace_270);
                                                            while !pop_done {
                                                                let op1: *const Operator =
                                                                    pop.constructor.get::<unsafe fn(
                                                                        *mut MachineOperatorBuilder,
                                                                    )
                                                                        -> *const Operator, _>(
                                                                        machine1
                                                                    )(
                                                                        pop.constructor.adjust(machine1)
                                                                    );
                                                                let op2: *const Operator =
                                                                    pop.constructor.get::<unsafe fn(
                                                                        *mut MachineOperatorBuilder,
                                                                    )
                                                                        -> *const Operator, _>(
                                                                        machine2
                                                                    )(
                                                                        pop.constructor.adjust(machine2)
                                                                    );
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(&raw mut gtest_ar, c"op1".as_ptr(), c"op2".as_ptr(), &raw const op1, &raw const op2);
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_4, Message);
                                                                            rt::temp!(t_6, AssertHelper);
                                                                            Message::ctor(t_4.p());
                                                                            let a_5 = t_4.live() as *const Message;
                                                                            AssertHelper::ctor(t_6.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 273, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_6.live(), a_5);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::Compare_i32_i32(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_input_count".as_ptr(),
                                                                        c"op1->ValueInputCount()".as_ptr(),
                                                                        &raw const pop.value_input_count,
                                                                        &Operator::ValueInputCount(op1),
                                                                    );
                                                                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_7, Message);
                                                                            rt::temp!(t_9, AssertHelper);
                                                                            Message::ctor(t_7.p());
                                                                            let a_8 = t_7.live() as *const Message;
                                                                            AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 274, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_9.live(), a_8);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::Compare_i32_i32(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.control_input_count".as_ptr(),
                                                                        c"op1->ControlInputCount()".as_ptr(),
                                                                        &raw const pop.control_input_count,
                                                                        &Operator::ControlInputCount(op1),
                                                                    );
                                                                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_10, Message);
                                                                            rt::temp!(t_12, AssertHelper);
                                                                            Message::ctor(t_10.p());
                                                                            let a_11 = t_10.live() as *const Message;
                                                                            AssertHelper::ctor(t_12.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 275, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_12.live(), a_11);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::Compare_i32_i32(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_output_count".as_ptr(),
                                                                        c"op1->ValueOutputCount()".as_ptr(),
                                                                        &raw const pop.value_output_count,
                                                                        &Operator::ValueOutputCount(op1),
                                                                    );
                                                                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_13, Message);
                                                                            rt::temp!(t_15, AssertHelper);
                                                                            Message::ctor(t_13.p());
                                                                            let a_14 = t_13.live() as *const Message;
                                                                            AssertHelper::ctor(t_15.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 276, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_15.live(), a_14);
                                                                        }
                                                                    }
                                                                }
                                                                pop_done = true;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            machine_rep2_done = true;
                                        }
                                    }
                                }
                            }
                        }
                        machine_rep1_done = true;
                    }
                }
            }
        }
    }
}

pub static MachinePureOperatorTest_PureOperators_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MachinePureOperatorTest_PureOperators_Test_test_info_() {
    *MachinePureOperatorTest_PureOperators_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_085d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachinePureOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PureOperators".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            GetTypeId_MachinePureOperatorTest(),
            SuiteApiResolver::<MachinePureOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver::<MachinePureOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                265,
            ),
            unique_ptr_085d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MachinePureOperatorTest_PureOperators_Test>>(
                    TestFactoryImpl::<MachinePureOperatorTest_PureOperators_Test>::internal_new_7757f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachinePureOperatorTest_PureOperators_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachinePureOperatorTest::dtor(this as *mut MachinePureOperatorTest); }
}

// Optional operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalOperatorEntry {
    pub constructor: rt::MemberFn,
    pub enabling_flag: MachineOperatorBuilder_Flag,
    pub constructor_name: *const i8,
    pub value_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
}

pub unsafe fn op_shl_OptionalOperatorEntry_ref(os: *mut ostream, pop: *const OptionalOperatorEntry) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, (*pop).constructor_name)
}

pub static kOptionalOperators: rt::Const<[OptionalOperatorEntry; 7]> = rt::Const::new([
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64RoundDown as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilder::kFloat64RoundDown,
        constructor_name: c"Float64RoundDown".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64RoundTruncate as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilder::kFloat64RoundTruncate,
        constructor_name: c"Float64RoundTruncate".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64RoundTiesAway as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilder::kFloat64RoundTiesAway,
        constructor_name: c"Float64RoundTiesAway".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float64Select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilder::kFloat64Select,
        constructor_name: c"Float64Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Float32Select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilder::kFloat32Select,
        constructor_name: c"Float32Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word32Select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilder::kWord32Select,
        constructor_name: c"Word32Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::Word64Select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilder::kWord64Select,
        constructor_name: c"Word64Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTest_vtable {
    pub destroy: unsafe fn(*mut MachineOptionalOperatorTest),
    pub delete: unsafe fn(*mut MachineOptionalOperatorTest),
    pub SetUp: unsafe fn(*mut MachineOptionalOperatorTest),
    pub TearDown: unsafe fn(*mut MachineOptionalOperatorTest),
    pub TestBody: unsafe fn(*mut MachineOptionalOperatorTest),
    pub Setup: unsafe fn(*mut MachineOptionalOperatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptionalOperatorTest_VTABLE: rt::Const<(rt::VTable<MachineOptionalOperatorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOptionalOperatorTest_vtable {
            destroy: MachineOptionalOperatorTest::dtor,
            delete: |p0| unsafe {
                MachineOptionalOperatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MachineOptionalOperatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const MachineOptionalOperatorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn word_rep(this: *mut Self) -> MachineRepresentation { MachineType::PointerRepresentation() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTest_OptionalOperators_Test {
    pub base: MachineOptionalOperatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTest_OptionalOperators_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptionalOperatorTest_OptionalOperators_Test),
    pub delete: unsafe fn(*mut MachineOptionalOperatorTest_OptionalOperators_Test),
    pub SetUp: unsafe fn(*mut MachineOptionalOperatorTest_OptionalOperators_Test),
    pub TearDown: unsafe fn(*mut MachineOptionalOperatorTest_OptionalOperators_Test),
    pub TestBody: unsafe fn(*mut MachineOptionalOperatorTest_OptionalOperators_Test),
    pub Setup:
        unsafe fn(*mut MachineOptionalOperatorTest_OptionalOperators_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptionalOperatorTest_OptionalOperators_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptionalOperatorTest_OptionalOperators_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptionalOperatorTest_OptionalOperators_Test_vtable {
        destroy: MachineOptionalOperatorTest_OptionalOperators_Test::dtor,
        delete: |p0| unsafe {
            MachineOptionalOperatorTest_OptionalOperators_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MachineOptionalOperatorTest_OptionalOperators_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptionalOperatorTest_OptionalOperators_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptionalOperatorTest::ctor(this as *mut MachineOptionalOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptionalOperatorTest_OptionalOperators_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for pop in rt::values_in(kOptionalOperators.p()) {
            let mut pop_done = false;
            while !pop_done {
                {
                    rt::local!(gtest_trace_326, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_326,
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            326,
                            Message::op_shl_OptionalOperatorEntry(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<4>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        rt::literal(b"pop\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const pop,
                            ),
                        );
                    }
                    let _gtest_trace_326 = rt::guard(gtest_trace_326);
                    while !pop_done {
                        for machine_rep1 in rt::values_in(kMachineReps.p()) {
                            let mut machine_rep1_done = false;
                            while !machine_rep1_done {
                                {
                                    rt::local!(gtest_trace_327, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_327,
                                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                            327,
                                            Message::op_shl_MachineRepresentation(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<13>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        rt::literal(b"machine_rep1\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                machine_rep1,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_327 = rt::guard(gtest_trace_327);
                                    while !machine_rep1_done {
                                        {
                                            rt::local!(machine1, MachineOperatorBuilder);
                                            MachineOperatorBuilder::ctor(machine1, WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>), machine_rep1, EnumSet::<MachineOperatorBuilder_Flag, usize>::new_initializer_list_Flag(initializer_list::<u8> { __begin_: &[pop.enabling_flag] as *const [MachineOperatorBuilder_Flag; 1] as *const MachineOperatorBuilder_Flag, __size_: 1 }), MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport());
                                            for machine_rep2 in rt::values_in(kMachineReps.p()) {
                                                let mut machine_rep2_done = false;
                                                while !machine_rep2_done {
                                                    {
                                                        rt::local!(gtest_trace_330, ScopedTrace);
                                                        {
                                                            rt::temp!(t_3, Message);
                                                            ScopedTrace::ctor_Message(gtest_trace_330, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 330, Message::op_shl_MachineRepresentation(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<13>({
                                                                Message::ctor(t_3.p());
                                                                t_3.live()
                                                            }, rt::literal(b"machine_rep2\0")), rt::literal(b" = \0")), machine_rep2));
                                                        }
                                                        let _gtest_trace_330 = rt::guard(gtest_trace_330);
                                                        while !machine_rep2_done {
                                                            {
                                                                rt::local!(machine2, MachineOperatorBuilder);
                                                                MachineOperatorBuilder::ctor(machine2, WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>), machine_rep2, EnumSet::<MachineOperatorBuilder_Flag, usize>::new_initializer_list_Flag(initializer_list::<u8> { __begin_: &[pop.enabling_flag] as *const [MachineOperatorBuilder_Flag; 1] as *const MachineOperatorBuilder_Flag, __size_: 1 }), MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport());
                                                                let op1 = pop.constructor.get::<unsafe fn(
                                                                    *mut MachineOperatorBuilder,
                                                                )
                                                                    -> OptionalOperator, _>(
                                                                    machine1
                                                                )(
                                                                    pop.constructor.adjust(machine1)
                                                                )
                                                                .op();
                                                                let op2 = pop.constructor.get::<unsafe fn(
                                                                    *mut MachineOperatorBuilder,
                                                                )
                                                                    -> OptionalOperator, _>(
                                                                    machine2
                                                                )(
                                                                    pop.constructor.adjust(machine2)
                                                                )
                                                                .op();
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(&raw mut gtest_ar, c"op1".as_ptr(), c"op2".as_ptr(), &raw const op1, &raw const op2);
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_4, Message);
                                                                            rt::temp!(t_6, AssertHelper);
                                                                            Message::ctor(t_4.p());
                                                                            let a_5 = t_4.live() as *const Message;
                                                                            AssertHelper::ctor(t_6.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 335, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_6.live(), a_5);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::Compare_i32_i32(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_input_count".as_ptr(),
                                                                        c"op1->ValueInputCount()".as_ptr(),
                                                                        &raw const pop.value_input_count,
                                                                        &Operator::ValueInputCount(op1),
                                                                    );
                                                                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_7, Message);
                                                                            rt::temp!(t_9, AssertHelper);
                                                                            Message::ctor(t_7.p());
                                                                            let a_8 = t_7.live() as *const Message;
                                                                            AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 336, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_9.live(), a_8);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::Compare_i32_i32(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.control_input_count".as_ptr(),
                                                                        c"op1->ControlInputCount()".as_ptr(),
                                                                        &raw const pop.control_input_count,
                                                                        &Operator::ControlInputCount(op1),
                                                                    );
                                                                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_10, Message);
                                                                            rt::temp!(t_12, AssertHelper);
                                                                            Message::ctor(t_10.p());
                                                                            let a_11 = t_10.live() as *const Message;
                                                                            AssertHelper::ctor(t_12.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 337, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_12.live(), a_11);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::Compare_i32_i32(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_output_count".as_ptr(),
                                                                        c"op1->ValueOutputCount()".as_ptr(),
                                                                        &raw const pop.value_output_count,
                                                                        &Operator::ValueOutputCount(op1),
                                                                    );
                                                                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t_13, Message);
                                                                            rt::temp!(t_15, AssertHelper);
                                                                            Message::ctor(t_13.p());
                                                                            let a_14 = t_13.live() as *const Message;
                                                                            AssertHelper::ctor(t_15.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 338, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::op_assign(t_15.live(), a_14);
                                                                        }
                                                                    }
                                                                }
                                                                rt::local!(machine3, MachineOperatorBuilder);
                                                                MachineOperatorBuilder::ctor(machine3, WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>), MachineOptionalOperatorTest::word_rep(this as *mut MachineOptionalOperatorTest), MachineOperatorBuilder::kNoFlags, MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport());
                                                                {
                                                                    let mut gtest_are_ = AssertionResultExpectation {
                                                                        assertion_result: AssertionResult::new_bool_0(
                                                                            pop.constructor
                                                                                .get::<unsafe fn(
                                                                                *mut MachineOperatorBuilder,
                                                                            )
                                                                                -> OptionalOperator, _>(
                                                                                machine1
                                                                            )(
                                                                                pop.constructor.adjust(machine1)
                                                                            )
                                                                            .IsSupported(),
                                                                        ),
                                                                        expected_result: true,
                                                                    };
                                                                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                                    if !AssertionResultExpectation::to_bool(
                                                                        &raw const gtest_are_,
                                                                    ) {
                                                                        {
                                                                            rt::temp!(t_16, Message);
                                                                            rt::temp!(t_19, basic_string<i8>);
                                                                            rt::temp!(t_18, AssertHelper);
                                                                            Message::ctor(t_16.p());
                                                                            let a_17 = t_16.live() as *const Message;
                                                                            AssertHelper::ctor_string_view(t_18.p(), TestPartResult::kNonFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), __size_: 58, _of: std::marker::PhantomData }, 341, <basic_string<i8>>::to_string_view({
                                                                                GetBoolAssertionFailureMessage(t_19.p(), &raw const gtest_are_.assertion_result, c"(machine1.*pop.constructor)().IsSupported()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                                t_19.live()
                                                                            }));
                                                                            AssertHelper::op_assign(t_18.live(), a_17);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_are_ = AssertionResultExpectation {
                                                                        assertion_result: AssertionResult::new_bool_0(
                                                                            pop.constructor
                                                                                .get::<unsafe fn(
                                                                                *mut MachineOperatorBuilder,
                                                                            )
                                                                                -> OptionalOperator, _>(
                                                                                machine3
                                                                            )(
                                                                                pop.constructor.adjust(machine3)
                                                                            )
                                                                            .IsSupported(),
                                                                        ),
                                                                        expected_result: false,
                                                                    };
                                                                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                                    if !AssertionResultExpectation::to_bool(
                                                                        &raw const gtest_are_,
                                                                    ) {
                                                                        {
                                                                            rt::temp!(t_20, Message);
                                                                            rt::temp!(t_23, basic_string<i8>);
                                                                            rt::temp!(t_22, AssertHelper);
                                                                            Message::ctor(t_20.p());
                                                                            let a_21 = t_20.live() as *const Message;
                                                                            AssertHelper::ctor_string_view(t_22.p(), TestPartResult::kNonFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), __size_: 58, _of: std::marker::PhantomData }, 342, <basic_string<i8>>::to_string_view({
                                                                                GetBoolAssertionFailureMessage(t_23.p(), &raw const gtest_are_.assertion_result, c"(machine3.*pop.constructor)().IsSupported()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                                                t_23.live()
                                                                            }));
                                                                            AssertHelper::op_assign(t_22.live(), a_21);
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            machine_rep2_done = true;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        machine_rep1_done = true;
                                    }
                                }
                            }
                        }
                        pop_done = true;
                    }
                }
            }
        }
    }
}

pub static MachineOptionalOperatorTest_OptionalOperators_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MachineOptionalOperatorTest_OptionalOperators_Test_test_info_() {
    *MachineOptionalOperatorTest_OptionalOperators_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7ca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptionalOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptionalOperators".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    325,
                );
                t_2.live()
            },
            GetTypeId_MachineOptionalOperatorTest(),
            SuiteApiResolver::<MachineOptionalOperatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<MachineOptionalOperatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                325,
            ),
            unique_ptr_f7ca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MachineOptionalOperatorTest_OptionalOperators_Test>>(
                    TestFactoryImpl::<MachineOptionalOperatorTest_OptionalOperators_Test>::internal_new_7cc26(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptionalOperatorTest_OptionalOperators_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineOptionalOperatorTest::dtor(this as *mut MachineOptionalOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test),
    pub delete: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test),
    pub SetUp: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test),
    pub TearDown: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test),
    pub TestBody: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test),
    pub Setup: unsafe fn(
        *mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_vtable {
        destroy: MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test::dtor,
        delete: |p0| unsafe {
            MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            machine_representation::kWord32,
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32And()".as_ptr(),
                c"machine.WordAnd()".as_ptr(),
                &MachineOperatorBuilder::Word32And(machine),
                &MachineOperatorBuilder::WordAnd(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Or()".as_ptr(),
                c"machine.WordOr()".as_ptr(),
                &MachineOperatorBuilder::Word32Or(machine),
                &MachineOperatorBuilder::WordOr(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        357,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Xor()".as_ptr(),
                c"machine.WordXor()".as_ptr(),
                &MachineOperatorBuilder::Word32Xor(machine),
                &MachineOperatorBuilder::WordXor(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Shl()".as_ptr(),
                c"machine.WordShl()".as_ptr(),
                &MachineOperatorBuilder::Word32Shl(machine),
                &MachineOperatorBuilder::WordShl(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Shr()".as_ptr(),
                c"machine.WordShr()".as_ptr(),
                &MachineOperatorBuilder::Word32Shr(machine),
                &MachineOperatorBuilder::WordShr(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Sar()".as_ptr(),
                c"machine.WordSar()".as_ptr(),
                &MachineOperatorBuilder::Word32Sar(machine),
                &MachineOperatorBuilder::WordSar(machine, shift_kind::kNormal),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Ror()".as_ptr(),
                c"machine.WordRor()".as_ptr(),
                &MachineOperatorBuilder::Word32Ror(machine),
                &MachineOperatorBuilder::WordRor(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Equal()".as_ptr(),
                c"machine.WordEqual()".as_ptr(),
                &MachineOperatorBuilder::Word32Equal(machine),
                &MachineOperatorBuilder::WordEqual(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Add()".as_ptr(),
                c"machine.IntAdd()".as_ptr(),
                &MachineOperatorBuilder::Int32Add(machine),
                &MachineOperatorBuilder::IntAdd(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Sub()".as_ptr(),
                c"machine.IntSub()".as_ptr(),
                &MachineOperatorBuilder::Int32Sub(machine),
                &MachineOperatorBuilder::IntSub(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Mul()".as_ptr(),
                c"machine.IntMul()".as_ptr(),
                &MachineOperatorBuilder::Int32Mul(machine),
                &MachineOperatorBuilder::IntMul(machine),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Div()".as_ptr(),
                c"machine.IntDiv()".as_ptr(),
                &MachineOperatorBuilder::Int32Div(machine),
                &MachineOperatorBuilder::IntDiv(machine),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Uint32Div()".as_ptr(),
                c"machine.UintDiv()".as_ptr(),
                &MachineOperatorBuilder::Uint32Div(machine),
                &MachineOperatorBuilder::UintDiv(machine),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Mod()".as_ptr(),
                c"machine.IntMod()".as_ptr(),
                &MachineOperatorBuilder::Int32Mod(machine),
                &MachineOperatorBuilder::IntMod(machine),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Uint32Mod()".as_ptr(),
                c"machine.UintMod()".as_ptr(),
                &MachineOperatorBuilder::Uint32Mod(machine),
                &MachineOperatorBuilder::UintMod(machine),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int32LessThan()".as_ptr(),
                c"machine.IntLessThan()".as_ptr(),
                &MachineOperatorBuilder::Int32LessThan(machine),
                &MachineOperatorBuilder::IntLessThan(machine),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        371,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int32LessThanOrEqual()".as_ptr(),
                c"machine.IntLessThanOrEqual()".as_ptr(),
                &MachineOperatorBuilder::Int32LessThanOrEqual(machine),
                &MachineOperatorBuilder::IntLessThanOrEqual(machine),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_test_info_() {
    *MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd56);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PseudoOperatorsWhenWordSizeIs32Bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                354,
            ),
            unique_ptr_dd56::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test>,
                >(TestFactoryImpl::<
                    MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test,
                >::internal_new_fe7bc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOperatorTest_PseudoOperatorsWhenWordSizeIs32Bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test),
    pub delete: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test),
    pub SetUp: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test),
    pub TearDown: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test),
    pub TestBody: unsafe fn(*mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test),
    pub Setup: unsafe fn(
        *mut MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_vtable {
        destroy: MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test::dtor,
        delete: |p0| unsafe {
            MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            machine_representation::kWord64,
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64And()".as_ptr(),
                c"machine.WordAnd()".as_ptr(),
                &MachineOperatorBuilder::Word64And(machine),
                &MachineOperatorBuilder::WordAnd(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Or()".as_ptr(),
                c"machine.WordOr()".as_ptr(),
                &MachineOperatorBuilder::Word64Or(machine),
                &MachineOperatorBuilder::WordOr(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Xor()".as_ptr(),
                c"machine.WordXor()".as_ptr(),
                &MachineOperatorBuilder::Word64Xor(machine),
                &MachineOperatorBuilder::WordXor(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Shl()".as_ptr(),
                c"machine.WordShl()".as_ptr(),
                &MachineOperatorBuilder::Word64Shl(machine),
                &MachineOperatorBuilder::WordShl(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Shr()".as_ptr(),
                c"machine.WordShr()".as_ptr(),
                &MachineOperatorBuilder::Word64Shr(machine),
                &MachineOperatorBuilder::WordShr(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Sar()".as_ptr(),
                c"machine.WordSar()".as_ptr(),
                &MachineOperatorBuilder::Word64Sar(machine),
                &MachineOperatorBuilder::WordSar(machine, shift_kind::kNormal),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Ror()".as_ptr(),
                c"machine.WordRor()".as_ptr(),
                &MachineOperatorBuilder::Word64Ror(machine),
                &MachineOperatorBuilder::WordRor(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Equal()".as_ptr(),
                c"machine.WordEqual()".as_ptr(),
                &MachineOperatorBuilder::Word64Equal(machine),
                &MachineOperatorBuilder::WordEqual(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Add()".as_ptr(),
                c"machine.IntAdd()".as_ptr(),
                &MachineOperatorBuilder::Int64Add(machine),
                &MachineOperatorBuilder::IntAdd(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Sub()".as_ptr(),
                c"machine.IntSub()".as_ptr(),
                &MachineOperatorBuilder::Int64Sub(machine),
                &MachineOperatorBuilder::IntSub(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Mul()".as_ptr(),
                c"machine.IntMul()".as_ptr(),
                &MachineOperatorBuilder::Int64Mul(machine),
                &MachineOperatorBuilder::IntMul(machine),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Div()".as_ptr(),
                c"machine.IntDiv()".as_ptr(),
                &MachineOperatorBuilder::Int64Div(machine),
                &MachineOperatorBuilder::IntDiv(machine),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Uint64Div()".as_ptr(),
                c"machine.UintDiv()".as_ptr(),
                &MachineOperatorBuilder::Uint64Div(machine),
                &MachineOperatorBuilder::UintDiv(machine),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Mod()".as_ptr(),
                c"machine.IntMod()".as_ptr(),
                &MachineOperatorBuilder::Int64Mod(machine),
                &MachineOperatorBuilder::IntMod(machine),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Uint64Mod()".as_ptr(),
                c"machine.UintMod()".as_ptr(),
                &MachineOperatorBuilder::Uint64Mod(machine),
                &MachineOperatorBuilder::UintMod(machine),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        392,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int64LessThan()".as_ptr(),
                c"machine.IntLessThan()".as_ptr(),
                &MachineOperatorBuilder::Int64LessThan(machine),
                &MachineOperatorBuilder::IntLessThan(machine),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"machine.Int64LessThanOrEqual()".as_ptr(),
                c"machine.IntLessThanOrEqual()".as_ptr(),
                &MachineOperatorBuilder::Int64LessThanOrEqual(machine),
                &MachineOperatorBuilder::IntLessThanOrEqual(machine),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        394,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_test_info_() {
    *MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ea5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PseudoOperatorsWhenWordSizeIs64Bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    376,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                376,
            ),
            unique_ptr_9ea5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test>,
                >(TestFactoryImpl::<
                    MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test,
                >::internal_new_d854a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOperatorTest_PseudoOperatorsWhenWordSizeIs64Bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}
