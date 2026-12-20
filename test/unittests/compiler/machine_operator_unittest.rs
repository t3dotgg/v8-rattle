// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/machine-operator-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest,
    UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest,
    UniquePtrMachineOptionalOperatorTestOptionalOperatorsTest, UniquePtrMachinePureOperatorTestPureOperatorsTest,
    allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleMachineRepresentationTuple, get_t_0_tuple_2, get_t_1_tuple_2, make_tuple_move, tuple, tuple_2,
};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::machine_operator::{
    AlignmentRequirements, MachineOperatorBuilder, MachineOperatorBuilderFlag, OptionalOperator, ShiftKind,
    StoreRepresentation, load_representation_of, store_representation_of,
};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_machine_optional_operator_test, get_type_id_machine_pure_operator_test, get_type_id_test_with_zone,
};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, GetParam, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest,
    WithParamInterface, WithParamInterfaceMachineRepresentation, WithParamInterfaceVtableMachineRepresentation,
    WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    combine, combine_write_barrier_kind, values, values_in,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithZone, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolderMachineRepresentation, CartesianProductHolderMachineType,
    CartesianProductHolderWriteBarrierKind, ParamGenerator, ParamGeneratorMachineRepresentationMachineType,
    ParameterizedTestSuiteInfoMachineLoadOperatorTest, ParameterizedTestSuiteInfoVtable,
    ParameterizedTestSuiteRegistry, TestMetaFactoryBase, TestMetaFactoryBaseMachineRepresentation,
    TestMetaFactoryMachineLoadOperatorTestInstancesAreGloballySharedTest,
    TestMetaFactoryMachineLoadOperatorTestNumberOfInputsAndOutputsTest,
    TestMetaFactoryMachineLoadOperatorTestOpcodeIsCorrectTest,
    TestMetaFactoryMachineLoadOperatorTestParameterIsCorrectTest, TestMetaFactoryVtable, TestParamInfo,
    TestParamInfoMachineRepresentation, ValueArray, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestWithParamVtable<T> {
    pub base_with_zone_mixin: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub base_with_param_interface: WithParamInterface_2<tuple_2<MachineRepresentation, T>>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MachineOperatorTestWithParam =
    MachineOperatorTestWithParamVtable<tuple_2<MachineRepresentation, WriteBarrierKind>>;

impl MachineOperatorTestWithParam {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        (*this).base_with_param_interface = WithParamInterface_2::<TupleMachineRepresentationTuple>::new();
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_REPRESENTATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_REPRESENTATION_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<TupleMachineRepresentationTuple>::destroy(&raw mut (*this).base_with_param_interface);
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

impl MachineOperatorTestWithParamVtable<MachineType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        (*this).base_with_param_interface = WithParamInterfaceMachineRepresentation::new();
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterfaceMachineRepresentation::destroy(&raw mut (*this).base_with_param_interface);
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

impl<T: Copy> MachineOperatorTestWithParamVtable<T> {
    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation
    where
        WithParamInterface_2<tuple_2<MachineRepresentation, T>>: GetParam<T>,
    {
        *get_t_0_tuple_2::<MachineRepresentation, T>(
            <WithParamInterface_2<tuple_2<MachineRepresentation, T>> as GetParam<T>>::get_param(),
        )
    }

    #[inline]
    pub unsafe fn get_param(this: *const Self) -> *const T
    where
        WithParamInterface_2<tuple_2<MachineRepresentation, T>>: GetParam<T>,
    {
        get_t_1_tuple_2::<MachineRepresentation, T>(
            <WithParamInterface_2<tuple_2<MachineRepresentation, T>> as GetParam<T>>::get_param(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestWithParamVtable_2<T> {
    pub destroy: unsafe fn(*mut MachineOperatorTestWithParamVtable<T>),
    pub delete: unsafe fn(*mut MachineOperatorTestWithParamVtable<T>),
    pub set_up: unsafe fn(*mut MachineOperatorTestWithParamVtable<T>),
    pub tear_down: unsafe fn(*mut MachineOperatorTestWithParamVtable<T>),
    pub test_body: unsafe fn(*mut MachineOperatorTestWithParamVtable<T>),
    pub setup: unsafe fn(*mut MachineOperatorTestWithParamVtable<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub type MachineOperatorTestWithParamVtableMachineRepresentation =
    MachineOperatorTestWithParamVtable_2<tuple_2<MachineRepresentation, WriteBarrierKind>>;

pub static MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTestWithParamVtableMachineRepresentation>,
    rt::VTable<WithParamInterface<TupleMachineRepresentationTuple>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOperatorTestWithParamVtableMachineRepresentation {
            destroy: MachineOperatorTestWithParam::destroy,
            delete: |p0| unsafe {
                MachineOperatorTestWithParam::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineOperatorTestWithParam, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleMachineRepresentationTuple> {
            destroy: |p0| unsafe {
                MachineOperatorTestWithParam::destroy(
                    (p0 as *mut u8).sub(offset_of!(MachineOperatorTestWithParam, base_with_param_interface))
                        as *mut MachineOperatorTestWithParam,
                )
            },
            delete: |p0| unsafe {
                MachineOperatorTestWithParam::destroy(
                    (p0 as *mut u8).sub(offset_of!(MachineOperatorTestWithParam, base_with_param_interface))
                        as *mut MachineOperatorTestWithParam,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MachineOperatorTestWithParam, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTestWithParamVtable_2<MachineType>>,
    rt::VTable<WithParamInterfaceVtableMachineRepresentation>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOperatorTestWithParamVtable_2::<MachineType> {
            destroy: MachineOperatorTestWithParamVtable::<MachineType>::destroy,
            delete: |p0| unsafe {
                MachineOperatorTestWithParamVtable::<MachineType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineOperatorTestWithParamVtable<MachineType>, base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableMachineRepresentation {
            destroy: |p0| unsafe {
                MachineOperatorTestWithParamVtable::<MachineType>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineOperatorTestWithParamVtable<MachineType>, base_with_param_interface))
                        as *mut MachineOperatorTestWithParamVtable<MachineType>,
                )
            },
            delete: |p0| unsafe {
                MachineOperatorTestWithParamVtable::<MachineType>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineOperatorTestWithParamVtable<MachineType>, base_with_param_interface))
                        as *mut MachineOperatorTestWithParamVtable<MachineType>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineOperatorTestWithParamVtable<MachineType>, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static MACHINE_REPS: rt::Const<[MachineRepresentation; 2]> =
    rt::Const::new([MachineRepresentation::Word32, MachineRepresentation::Word64]);

pub static MACHINE_TYPES_FOR_ACCESS: rt::Const<[MachineType; 11]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Uint64 },
    MachineType { representation: MachineRepresentation::Tagged, semantic: MachineSemantic::Any },
]);

pub static REPRESENTATIONS_FOR_STORE: rt::Const<[MachineRepresentation; 7]> = rt::Const::new([
    MachineRepresentation::Float32,
    MachineRepresentation::Float64,
    MachineRepresentation::Word8,
    MachineRepresentation::Word16,
    MachineRepresentation::Word32,
    MachineRepresentation::Word64,
    MachineRepresentation::Tagged,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestInstancesAreGloballySharedTest {
    pub base: MachineOperatorTestWithParamVtable<MachineType>,
}

impl MachineLoadOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine1 = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParamVtable::<MachineType>::representation(
                    this as *const MachineOperatorTestWithParamVtable<MachineType>
                ),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            machine2 = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParamVtable::<MachineType>::representation(
                    this as *const MachineOperatorTestWithParamVtable<MachineType>
                ),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine1.Load(GetParam())".as_ptr(),
                c"machine2.Load(GetParam())".as_ptr(),
                &MachineOperatorBuilder::load(
                    machine1,
                    *MachineOperatorTestWithParamVtable::<MachineType>::get_param(
                        this as *const MachineOperatorTestWithParamVtable<MachineType>,
                    ),
                ),
                &MachineOperatorBuilder::load(
                    machine2,
                    *MachineOperatorTestWithParamVtable::<MachineType>::get_param(
                        this as *const MachineOperatorTestWithParamVtable<MachineType>,
                    ),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        60,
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
    *GTEST_REGISTERING_DUMMY.p() = MachineLoadOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl MachineLoadOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::destroy(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoMachineLoadOperatorTest::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_load_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MachineLoadOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            57,
                        );
                        t_2.live()
                    },
                ),
                c"MachineLoadOperatorTest".as_ptr(),
                c"InstancesAreGloballyShared".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryMachineLoadOperatorTestInstancesAreGloballySharedTest>())
                        as *mut TestMetaFactoryMachineLoadOperatorTestInstancesAreGloballySharedTest,
                    TestMetaFactoryMachineLoadOperatorTestInstancesAreGloballySharedTest::new(),
                ) as *mut TestMetaFactoryBaseMachineRepresentation,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        57,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::construct(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestInstancesAreGloballySharedTestVtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTestInstancesAreGloballySharedTest),
    pub delete: unsafe fn(*mut MachineLoadOperatorTestInstancesAreGloballySharedTest),
    pub set_up: unsafe fn(*mut MachineLoadOperatorTestInstancesAreGloballySharedTest),
    pub tear_down: unsafe fn(*mut MachineLoadOperatorTestInstancesAreGloballySharedTest),
    pub test_body: unsafe fn(*mut MachineLoadOperatorTestInstancesAreGloballySharedTest),
    pub setup:
        unsafe fn(*mut MachineLoadOperatorTestInstancesAreGloballySharedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTestInstancesAreGloballySharedTestVtable>,
    rt::VTable<WithParamInterfaceVtableMachineRepresentation>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineLoadOperatorTestInstancesAreGloballySharedTestVtable {
            destroy: MachineLoadOperatorTestInstancesAreGloballySharedTest::destroy,
            delete: |p0| unsafe {
                MachineLoadOperatorTestInstancesAreGloballySharedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MachineLoadOperatorTestInstancesAreGloballySharedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineLoadOperatorTestInstancesAreGloballySharedTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableMachineRepresentation {
            destroy: |p0| unsafe {
                MachineLoadOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                ))
                    as *mut MachineLoadOperatorTestInstancesAreGloballySharedTest)
            },
            delete: |p0| unsafe {
                MachineLoadOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                ))
                    as *mut MachineLoadOperatorTestInstancesAreGloballySharedTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTestInstancesAreGloballySharedTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestNumberOfInputsAndOutputsTest {
    pub base: MachineOperatorTestWithParamVtable<MachineType>,
}

impl MachineLoadOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParamVtable::<MachineType>::representation(
                    this as *const MachineOperatorTestWithParamVtable<MachineType>
                ),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        let op = MachineOperatorBuilder::load(
            machine,
            *MachineOperatorTestWithParamVtable::<MachineType>::get_param(
                this as *const MachineOperatorTestWithParamVtable<MachineType>,
            ),
        );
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        68,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        69,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        70,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        71,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        73,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        74,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_load_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p() =
        MachineLoadOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl MachineLoadOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::destroy(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoMachineLoadOperatorTest::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_load_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MachineLoadOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            64,
                        );
                        t_2.live()
                    },
                ),
                c"MachineLoadOperatorTest".as_ptr(),
                c"NumberOfInputsAndOutputs".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryMachineLoadOperatorTestNumberOfInputsAndOutputsTest>())
                        as *mut TestMetaFactoryMachineLoadOperatorTestNumberOfInputsAndOutputsTest,
                    TestMetaFactoryMachineLoadOperatorTestNumberOfInputsAndOutputsTest::new(),
                ) as *mut TestMetaFactoryBaseMachineRepresentation,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        64,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::construct(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestNumberOfInputsAndOutputsTestVtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest),
    pub delete: unsafe fn(*mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest),
    pub set_up: unsafe fn(*mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest),
    pub tear_down: unsafe fn(*mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest),
    pub test_body: unsafe fn(*mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest),
    pub setup:
        unsafe fn(*mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTestNumberOfInputsAndOutputsTestVtable>,
    rt::VTable<WithParamInterfaceVtableMachineRepresentation>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineLoadOperatorTestNumberOfInputsAndOutputsTestVtable {
            destroy: MachineLoadOperatorTestNumberOfInputsAndOutputsTest::destroy,
            delete: |p0| unsafe {
                MachineLoadOperatorTestNumberOfInputsAndOutputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MachineLoadOperatorTestNumberOfInputsAndOutputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineLoadOperatorTestNumberOfInputsAndOutputsTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableMachineRepresentation {
            destroy: |p0| unsafe {
                MachineLoadOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                ))
                    as *mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest)
            },
            delete: |p0| unsafe {
                MachineLoadOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                ))
                    as *mut MachineLoadOperatorTestNumberOfInputsAndOutputsTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestOpcodeIsCorrectTest {
    pub base: MachineOperatorTestWithParamVtable<MachineType>,
}

impl MachineLoadOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParamVtable::<MachineType>::representation(
                    this as *const MachineOperatorTestWithParamVtable<MachineType>
                ),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, u16>(
                &raw mut gtest_ar,
                c"IrOpcode::kLoad".as_ptr(),
                c"machine.Load(GetParam())->opcode()".as_ptr(),
                &IrOpcodeValue::Load,
                &Operator::opcode(MachineOperatorBuilder::load(
                    machine,
                    *MachineOperatorTestWithParamVtable::<MachineType>::get_param(
                        this as *const MachineOperatorTestWithParamVtable<MachineType>,
                    ),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_load_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p() =
        MachineLoadOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl MachineLoadOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::destroy(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoMachineLoadOperatorTest::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_load_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MachineLoadOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            79,
                        );
                        t_2.live()
                    },
                ),
                c"MachineLoadOperatorTest".as_ptr(),
                c"OpcodeIsCorrect".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryMachineLoadOperatorTestOpcodeIsCorrectTest>())
                        as *mut TestMetaFactoryMachineLoadOperatorTestOpcodeIsCorrectTest,
                    TestMetaFactoryMachineLoadOperatorTestOpcodeIsCorrectTest::new(),
                ) as *mut TestMetaFactoryBaseMachineRepresentation,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        79,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::construct(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestOpcodeIsCorrectTestVtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTestOpcodeIsCorrectTest),
    pub delete: unsafe fn(*mut MachineLoadOperatorTestOpcodeIsCorrectTest),
    pub set_up: unsafe fn(*mut MachineLoadOperatorTestOpcodeIsCorrectTest),
    pub tear_down: unsafe fn(*mut MachineLoadOperatorTestOpcodeIsCorrectTest),
    pub test_body: unsafe fn(*mut MachineLoadOperatorTestOpcodeIsCorrectTest),
    pub setup: unsafe fn(*mut MachineLoadOperatorTestOpcodeIsCorrectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTestOpcodeIsCorrectTestVtable>,
    rt::VTable<WithParamInterfaceVtableMachineRepresentation>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineLoadOperatorTestOpcodeIsCorrectTestVtable {
            destroy: MachineLoadOperatorTestOpcodeIsCorrectTest::destroy,
            delete: |p0| unsafe {
                MachineLoadOperatorTestOpcodeIsCorrectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MachineLoadOperatorTestOpcodeIsCorrectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableMachineRepresentation {
            destroy: |p0| unsafe {
                MachineLoadOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut MachineLoadOperatorTestOpcodeIsCorrectTest,
                )
            },
            delete: |p0| unsafe {
                MachineLoadOperatorTestOpcodeIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut MachineLoadOperatorTestOpcodeIsCorrectTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestParameterIsCorrectTest {
    pub base: MachineOperatorTestWithParamVtable<MachineType>,
}

impl MachineLoadOperatorTestParameterIsCorrectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParamVtable::<MachineType>::representation(
                    this as *const MachineOperatorTestWithParamVtable<MachineType>
                ),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MachineType, MachineType>(
                &raw mut gtest_ar,
                c"GetParam()".as_ptr(),
                c"LoadRepresentationOf(machine.Load(GetParam()))".as_ptr(),
                MachineOperatorTestWithParamVtable::<MachineType>::get_param(
                    this as *const MachineOperatorTestWithParamVtable<MachineType>,
                ),
                &load_representation_of(MachineOperatorBuilder::load(
                    machine,
                    *MachineOperatorTestWithParamVtable::<MachineType>::get_param(
                        this as *const MachineOperatorTestWithParamVtable<MachineType>,
                    ),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_load_operator_test_parameter_is_correct_test_gtest_registering_dummy() {
    *MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p() =
        MachineLoadOperatorTestParameterIsCorrectTest::add_to_registry();
}

impl MachineLoadOperatorTestParameterIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::destroy(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoMachineLoadOperatorTest::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_load_operator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MachineLoadOperatorTest".as_ptr(),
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
                                    c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            85,
                        );
                        t_2.live()
                    },
                ),
                c"MachineLoadOperatorTest".as_ptr(),
                c"ParameterIsCorrect".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryMachineLoadOperatorTestParameterIsCorrectTest>())
                        as *mut TestMetaFactoryMachineLoadOperatorTestParameterIsCorrectTest,
                    TestMetaFactoryMachineLoadOperatorTestParameterIsCorrectTest::new(),
                ) as *mut TestMetaFactoryBaseMachineRepresentation,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        85,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOperatorTestWithParamVtable::<MachineType>::construct(
            this as *mut MachineOperatorTestWithParamVtable<MachineType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestParameterIsCorrectTestVtable {
    pub destroy: unsafe fn(*mut MachineLoadOperatorTestParameterIsCorrectTest),
    pub delete: unsafe fn(*mut MachineLoadOperatorTestParameterIsCorrectTest),
    pub set_up: unsafe fn(*mut MachineLoadOperatorTestParameterIsCorrectTest),
    pub tear_down: unsafe fn(*mut MachineLoadOperatorTestParameterIsCorrectTest),
    pub test_body: unsafe fn(*mut MachineLoadOperatorTestParameterIsCorrectTest),
    pub setup: unsafe fn(*mut MachineLoadOperatorTestParameterIsCorrectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTestParameterIsCorrectTestVtable>,
    rt::VTable<WithParamInterfaceVtableMachineRepresentation>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineLoadOperatorTestParameterIsCorrectTestVtable {
            destroy: MachineLoadOperatorTestParameterIsCorrectTest::destroy,
            delete: |p0| unsafe {
                MachineLoadOperatorTestParameterIsCorrectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MachineLoadOperatorTestParameterIsCorrectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableMachineRepresentation {
            destroy: |p0| unsafe {
                MachineLoadOperatorTestParameterIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface))
                        as *mut MachineLoadOperatorTestParameterIsCorrectTest,
                )
            },
            delete: |p0| unsafe {
                MachineLoadOperatorTestParameterIsCorrectTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface))
                        as *mut MachineLoadOperatorTestParameterIsCorrectTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_machine_operator_test_machine_load_operator_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfoMachineRepresentation,
) {
    if always_false() {
        let mut t = rt::room!(tuple<CartesianProductHolderMachineType>);
        {
            rt::temp!(t_2, ParamGenerator<MachineRepresentation>);
            rt::temp!(t_3, ParamGenerator<MachineType>);
            rt::temp!(t_4, CartesianProductHolderMachineType);
            combine::<
                ParamGenerator<MachineRepresentation>,
                ParamGenerator<MachineType>,
                *const ParamGenerator<MachineRepresentation>,
            >(
                t_4.p(),
                {
                    values_in::<MachineRepresentation, 2>(t_2.p(), MACHINE_REPS.p());
                    t_2.live()
                },
                {
                    values_in::<MachineType, 11>(t_3.p(), MACHINE_TYPES_FOR_ACCESS.p());
                    t_3.live()
                },
            );
            make_tuple_move::<CartesianProductHolderMachineType>(&raw mut t, t_4.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name_2::<tuple_2<MachineRepresentation, MachineType>>(ret, *info);
}

pub unsafe fn gtest_machine_operator_test_machine_load_operator_test_eval_generator_(
    ret: *mut ParamGeneratorMachineRepresentationMachineType,
) {
    {
        rt::temp!(t, ParamGenerator<MachineRepresentation>);
        rt::temp!(t_2, ParamGenerator<MachineType>);
        rt::temp!(t_3, CartesianProductHolderMachineType);
        combine::<
            ParamGenerator<MachineRepresentation>,
            ParamGenerator<MachineType>,
            *const ParamGenerator<MachineRepresentation>,
        >(
            t_3.p(),
            {
                values_in::<MachineRepresentation, 2>(t.p(), MACHINE_REPS.p());
                t.live()
            },
            {
                values_in::<MachineType, 11>(t_2.p(), MACHINE_TYPES_FOR_ACCESS.p());
                t_2.live()
            },
        );
        CartesianProductHolderMachineType::to_machine_representation_tuple_param_generator_machine_type(
            ret,
            t_3.live(),
        );
    }
}

pub static GTEST_MACHINE_OPERATOR_TEST_MACHINE_LOAD_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_machine_operator_test_machine_load_operator_test_dummy() {
    *GTEST_MACHINE_OPERATOR_TEST_MACHINE_LOAD_OPERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoMachineLoadOperatorTest::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_load_operator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"MachineLoadOperatorTest".as_ptr(),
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
                <basic_string<i8>>::construct_with_s(
                    t_4.p(),
                    c"MachineOperatorTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_machine_operator_test_machine_load_operator_test_eval_generator_),
            Some(gtest_machine_operator_test_machine_load_operator_test_eval_generate_name_),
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
    pub base: MachineOperatorTestWithParam,
}

impl MachineStoreOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOperatorTestWithParam::construct(this as *mut MachineOperatorTestWithParam);
        *(this as *mut *const rt::Table) = &raw const MACHINE_STORE_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MACHINE_STORE_OPERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineOperatorTestWithParam::destroy(this as *mut MachineOperatorTestWithParam);
    }

    #[inline]
    pub unsafe fn get_param(this: *const Self) -> StoreRepresentation {
        StoreRepresentation::new(
            *get_t_0_tuple_2::<MachineRepresentation, WriteBarrierKind>(MachineOperatorTestWithParam::get_param(
                this as *const MachineOperatorTestWithParam,
            )),
            *get_t_1_tuple_2::<MachineRepresentation, WriteBarrierKind>(MachineOperatorTestWithParam::get_param(
                this as *const MachineOperatorTestWithParam,
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestVtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTest),
    pub delete: unsafe fn(*mut MachineStoreOperatorTest),
    pub set_up: unsafe fn(*mut MachineStoreOperatorTest),
    pub tear_down: unsafe fn(*mut MachineStoreOperatorTest),
    pub test_body: unsafe fn(*mut MachineStoreOperatorTest),
    pub setup: unsafe fn(*mut MachineStoreOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_STORE_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTestVtable>,
    rt::VTable<WithParamInterface<TupleMachineRepresentationTuple>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTestVtable {
            destroy: MachineStoreOperatorTest::destroy,
            delete: |p0| unsafe {
                MachineStoreOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleMachineRepresentationTuple> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface))
                        as *mut MachineStoreOperatorTest,
                )
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface))
                        as *mut MachineStoreOperatorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestInstancesAreGloballySharedTest {
    pub base: MachineStoreOperatorTest,
}

impl MachineStoreOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine1 = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParam::representation(this as *const MachineOperatorTestWithParam),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            machine2 = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParam::representation(this as *const MachineOperatorTestWithParam),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine1.Store(GetParam())".as_ptr(),
                c"machine2.Store(GetParam())".as_ptr(),
                &MachineOperatorBuilder::store(
                    machine1,
                    MachineStoreOperatorTest::get_param(this as *const MachineStoreOperatorTest),
                ),
                &MachineOperatorBuilder::store(
                    machine2,
                    MachineStoreOperatorTest::get_param(this as *const MachineStoreOperatorTest),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_instances_are_globally_shared_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_GTEST_REGISTERING_DUMMY.p() =
        MachineStoreOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl MachineStoreOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MachineStoreOperatorTest::destroy(this as *mut MachineStoreOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MachineStoreOperatorTest, TupleMachineRepresentationTuple>::add_test_pattern(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_store_operator_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
                <basic_string<i8>>::construct_with_s(t.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }, {
                CodeLocation::construct(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 115);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"InstancesAreGloballyShared".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>>()) as *mut TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>, TestMetaFactoryVtable::<Self, TupleMachineRepresentationTuple>::new()) as *mut TestMetaFactoryBase<TupleMachineRepresentationTuple>, {
                CodeLocation::construct(t_5.p(), {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                }, 115);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineStoreOperatorTest::construct(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestInstancesAreGloballySharedTestVtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTestInstancesAreGloballySharedTest),
    pub delete: unsafe fn(*mut MachineStoreOperatorTestInstancesAreGloballySharedTest),
    pub set_up: unsafe fn(*mut MachineStoreOperatorTestInstancesAreGloballySharedTest),
    pub tear_down: unsafe fn(*mut MachineStoreOperatorTestInstancesAreGloballySharedTest),
    pub test_body: unsafe fn(*mut MachineStoreOperatorTestInstancesAreGloballySharedTest),
    pub setup:
        unsafe fn(*mut MachineStoreOperatorTestInstancesAreGloballySharedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTestInstancesAreGloballySharedTestVtable>,
    rt::VTable<WithParamInterface<TupleMachineRepresentationTuple>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTestInstancesAreGloballySharedTestVtable {
            destroy: MachineStoreOperatorTestInstancesAreGloballySharedTest::destroy,
            delete: |p0| unsafe {
                MachineStoreOperatorTestInstancesAreGloballySharedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MachineStoreOperatorTestInstancesAreGloballySharedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineStoreOperatorTestInstancesAreGloballySharedTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleMachineRepresentationTuple> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestInstancesAreGloballySharedTest,
                    base.base.base_with_param_interface
                ))
                    as *mut MachineStoreOperatorTestInstancesAreGloballySharedTest)
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTestInstancesAreGloballySharedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestInstancesAreGloballySharedTest,
                    base.base.base_with_param_interface
                ))
                    as *mut MachineStoreOperatorTestInstancesAreGloballySharedTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestInstancesAreGloballySharedTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestNumberOfInputsAndOutputsTest {
    pub base: MachineStoreOperatorTest,
}

impl MachineStoreOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParam::representation(this as *const MachineOperatorTestWithParam),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        let op = MachineOperatorBuilder::store(
            machine,
            MachineStoreOperatorTest::get_param(this as *const MachineStoreOperatorTest),
        );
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        126,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        127,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        128,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        129,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        131,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        132,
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p() =
        MachineStoreOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl MachineStoreOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MachineStoreOperatorTest::destroy(this as *mut MachineStoreOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MachineStoreOperatorTest, TupleMachineRepresentationTuple>::add_test_pattern(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_store_operator_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
                <basic_string<i8>>::construct_with_s(t.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }, {
                CodeLocation::construct(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 122);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"NumberOfInputsAndOutputs".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>>()) as *mut TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>, TestMetaFactoryVtable::<Self, TupleMachineRepresentationTuple>::new()) as *mut TestMetaFactoryBase<TupleMachineRepresentationTuple>, {
                CodeLocation::construct(t_5.p(), {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                }, 122);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineStoreOperatorTest::construct(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE.0.1.slots
                as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestNumberOfInputsAndOutputsTestVtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest),
    pub delete: unsafe fn(*mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest),
    pub set_up: unsafe fn(*mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest),
    pub tear_down: unsafe fn(*mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest),
    pub test_body: unsafe fn(*mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest),
    pub setup:
        unsafe fn(*mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTestNumberOfInputsAndOutputsTestVtable>,
    rt::VTable<WithParamInterface<TupleMachineRepresentationTuple>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTestNumberOfInputsAndOutputsTestVtable {
            destroy: MachineStoreOperatorTestNumberOfInputsAndOutputsTest::destroy,
            delete: |p0| unsafe {
                MachineStoreOperatorTestNumberOfInputsAndOutputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MachineStoreOperatorTestNumberOfInputsAndOutputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleMachineRepresentationTuple> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
                    base.base.base_with_param_interface
                ))
                    as *mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest)
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTestNumberOfInputsAndOutputsTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
                    base.base.base_with_param_interface
                ))
                    as *mut MachineStoreOperatorTestNumberOfInputsAndOutputsTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestOpcodeIsCorrectTest {
    pub base: MachineStoreOperatorTest,
}

impl MachineStoreOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParam::representation(this as *const MachineOperatorTestWithParam),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, u16>(
                &raw mut gtest_ar,
                c"IrOpcode::kStore".as_ptr(),
                c"machine.Store(GetParam())->opcode()".as_ptr(),
                &IrOpcodeValue::Store,
                &Operator::opcode(MachineOperatorBuilder::store(
                    machine,
                    MachineStoreOperatorTest::get_param(this as *const MachineStoreOperatorTest),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p() =
        MachineStoreOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl MachineStoreOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MachineStoreOperatorTest::destroy(this as *mut MachineStoreOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MachineStoreOperatorTest, TupleMachineRepresentationTuple>::add_test_pattern(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_store_operator_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
                <basic_string<i8>>::construct_with_s(t.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }, {
                CodeLocation::construct(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 137);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"OpcodeIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>>()) as *mut TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>, TestMetaFactoryVtable::<Self, TupleMachineRepresentationTuple>::new()) as *mut TestMetaFactoryBase<TupleMachineRepresentationTuple>, {
                CodeLocation::construct(t_5.p(), {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                }, 137);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineStoreOperatorTest::construct(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestOpcodeIsCorrectTestVtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTestOpcodeIsCorrectTest),
    pub delete: unsafe fn(*mut MachineStoreOperatorTestOpcodeIsCorrectTest),
    pub set_up: unsafe fn(*mut MachineStoreOperatorTestOpcodeIsCorrectTest),
    pub tear_down: unsafe fn(*mut MachineStoreOperatorTestOpcodeIsCorrectTest),
    pub test_body: unsafe fn(*mut MachineStoreOperatorTestOpcodeIsCorrectTest),
    pub setup: unsafe fn(*mut MachineStoreOperatorTestOpcodeIsCorrectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTestOpcodeIsCorrectTestVtable>,
    rt::VTable<WithParamInterface<TupleMachineRepresentationTuple>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MachineStoreOperatorTestOpcodeIsCorrectTestVtable {
                destroy: MachineStoreOperatorTestOpcodeIsCorrectTest::destroy,
                delete: |p0| unsafe {
                    MachineStoreOperatorTestOpcodeIsCorrectTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: MachineStoreOperatorTestOpcodeIsCorrectTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                MachineStoreOperatorTestOpcodeIsCorrectTest,
                base.base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<TupleMachineRepresentationTuple> {
                destroy: |p0| unsafe {
                    MachineStoreOperatorTestOpcodeIsCorrectTest::destroy((p0 as *mut u8).sub(offset_of!(
                        MachineStoreOperatorTestOpcodeIsCorrectTest,
                        base.base.base_with_param_interface
                    ))
                        as *mut MachineStoreOperatorTestOpcodeIsCorrectTest)
                },
                delete: |p0| unsafe {
                    MachineStoreOperatorTestOpcodeIsCorrectTest::destroy((p0 as *mut u8).sub(offset_of!(
                        MachineStoreOperatorTestOpcodeIsCorrectTest,
                        base.base.base_with_param_interface
                    ))
                        as *mut MachineStoreOperatorTestOpcodeIsCorrectTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        MachineStoreOperatorTestOpcodeIsCorrectTest,
                        base.base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestParameterIsCorrectTest {
    pub base: MachineStoreOperatorTest,
}

impl MachineStoreOperatorTestParameterIsCorrectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineOperatorTestWithParam::representation(this as *const MachineOperatorTestWithParam),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<StoreRepresentation>(
                &raw mut gtest_ar,
                c"GetParam()".as_ptr(),
                c"StoreRepresentationOf(machine.Store(GetParam()))".as_ptr(),
                &MachineStoreOperatorTest::get_param(this as *const MachineStoreOperatorTest),
                store_representation_of(MachineOperatorBuilder::store(
                    machine,
                    MachineStoreOperatorTest::get_param(this as *const MachineStoreOperatorTest),
                )),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_parameter_is_correct_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p() =
        MachineStoreOperatorTestParameterIsCorrectTest::add_to_registry();
}

impl MachineStoreOperatorTestParameterIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MachineStoreOperatorTest::destroy(this as *mut MachineStoreOperatorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MachineStoreOperatorTest, TupleMachineRepresentationTuple>::add_test_pattern(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_store_operator_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
                <basic_string<i8>>::construct_with_s(t.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }, {
                CodeLocation::construct(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 143);
                t_2.live()
            }), c"MachineStoreOperatorTest".as_ptr(), c"ParameterIsCorrect".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>>()) as *mut TestMetaFactoryVtable<Self, TupleMachineRepresentationTuple>, TestMetaFactoryVtable::<Self, TupleMachineRepresentationTuple>::new()) as *mut TestMetaFactoryBase<TupleMachineRepresentationTuple>, {
                CodeLocation::construct(t_5.p(), {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                }, 143);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineStoreOperatorTest::construct(this as *mut MachineStoreOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestParameterIsCorrectTestVtable {
    pub destroy: unsafe fn(*mut MachineStoreOperatorTestParameterIsCorrectTest),
    pub delete: unsafe fn(*mut MachineStoreOperatorTestParameterIsCorrectTest),
    pub set_up: unsafe fn(*mut MachineStoreOperatorTestParameterIsCorrectTest),
    pub tear_down: unsafe fn(*mut MachineStoreOperatorTestParameterIsCorrectTest),
    pub test_body: unsafe fn(*mut MachineStoreOperatorTestParameterIsCorrectTest),
    pub setup: unsafe fn(*mut MachineStoreOperatorTestParameterIsCorrectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineStoreOperatorTestParameterIsCorrectTestVtable>,
    rt::VTable<WithParamInterface<TupleMachineRepresentationTuple>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineStoreOperatorTestParameterIsCorrectTestVtable {
            destroy: MachineStoreOperatorTestParameterIsCorrectTest::destroy,
            delete: |p0| unsafe {
                MachineStoreOperatorTestParameterIsCorrectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MachineStoreOperatorTestParameterIsCorrectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineStoreOperatorTestParameterIsCorrectTest, base.base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleMachineRepresentationTuple> {
            destroy: |p0| unsafe {
                MachineStoreOperatorTestParameterIsCorrectTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestParameterIsCorrectTest,
                    base.base.base_with_param_interface
                ))
                    as *mut MachineStoreOperatorTestParameterIsCorrectTest)
            },
            delete: |p0| unsafe {
                MachineStoreOperatorTestParameterIsCorrectTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestParameterIsCorrectTest,
                    base.base.base_with_param_interface
                ))
                    as *mut MachineStoreOperatorTestParameterIsCorrectTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MachineStoreOperatorTestParameterIsCorrectTest,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_machine_operator_test_machine_store_operator_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<TupleMachineRepresentationTuple>,
) {
    if always_false() {
        let mut t = rt::room!(tuple<CartesianProductHolderMachineRepresentation>);
        {
            rt::temp!(t_2, ParamGenerator<MachineRepresentation>);
            rt::temp!(t_4, ParamGenerator<MachineRepresentation>);
            let mut t_5 = rt::room!(ValueArray<WriteBarrierKind>);
            rt::temp!(t_3, CartesianProductHolderWriteBarrierKind);
            rt::temp!(t_6, CartesianProductHolderMachineRepresentation);
            combine::<
                ParamGenerator<MachineRepresentation>,
                CartesianProductHolderWriteBarrierKind,
                *const ParamGenerator<MachineRepresentation>,
            >(
                t_6.p(),
                {
                    values_in::<MachineRepresentation, 2>(t_2.p(), MACHINE_REPS.p());
                    t_2.live()
                },
                {
                    combine_write_barrier_kind(
                        t_3.p(),
                        {
                            values_in::<MachineRepresentation, 7>(t_4.p(), REPRESENTATIONS_FOR_STORE.p());
                            t_4.live()
                        },
                        {
                            t_5 = values::<WriteBarrierKind>(
                                WriteBarrierKind::NoWriteBarrier,
                                WriteBarrierKind::FullWriteBarrier,
                            );
                            &raw const t_5
                        },
                    );
                    t_3.live()
                },
            );
            make_tuple_move::<CartesianProductHolderMachineRepresentation>(&raw mut t, t_6.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name_2::<TupleMachineRepresentationTuple>(ret, *info);
}

pub unsafe fn gtest_machine_operator_test_machine_store_operator_test_eval_generator_(
    ret: *mut ParamGenerator<TupleMachineRepresentationTuple>,
) {
    {
        rt::temp!(t, ParamGenerator<MachineRepresentation>);
        rt::temp!(t_2, ParamGenerator<MachineRepresentation>);
        let mut t_4 = rt::room!(ValueArray<WriteBarrierKind>);
        rt::temp!(t_3, CartesianProductHolderWriteBarrierKind);
        rt::temp!(t_5, CartesianProductHolderMachineRepresentation);
        combine::<
            ParamGenerator<MachineRepresentation>,
            CartesianProductHolderWriteBarrierKind,
            *const ParamGenerator<MachineRepresentation>,
        >(
            t_5.p(),
            {
                values_in::<MachineRepresentation, 2>(t.p(), MACHINE_REPS.p());
                t.live()
            },
            {
                combine_write_barrier_kind(
                    t_3.p(),
                    {
                        values_in::<MachineRepresentation, 7>(t_2.p(), REPRESENTATIONS_FOR_STORE.p());
                        t_2.live()
                    },
                    {
                        t_4 = values::<WriteBarrierKind>(
                            WriteBarrierKind::NoWriteBarrier,
                            WriteBarrierKind::FullWriteBarrier,
                        );
                        &raw const t_4
                    },
                );
                t_3.live()
            },
        );
        CartesianProductHolderMachineRepresentation::to_machine_representation_tuple_param_generator(ret, t_5.live());
    }
}

pub static GTEST_MACHINE_OPERATOR_TEST_MACHINE_STORE_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_machine_operator_test_machine_store_operator_test_dummy() {
    *GTEST_MACHINE_OPERATOR_TEST_MACHINE_STORE_OPERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<MachineStoreOperatorTest, TupleMachineRepresentationTuple>::add_test_suite_instantiation(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_store_operator_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
            <basic_string<i8>>::construct_with_s(t.p(), c"MachineStoreOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        }, {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 154);
            t_2.live()
        }), {
            <basic_string<i8>>::construct_with_s(t_4.p(), c"MachineOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        }, Some(gtest_machine_operator_test_machine_store_operator_test_eval_generator_), Some(gtest_machine_operator_test_machine_store_operator_test_eval_generate_name_), c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 154)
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

pub unsafe fn print_pure_operator(os: *mut basic_ostream, pop: *const PureOperator) -> *mut basic_ostream {
    print_str(os, (*pop).constructor_name)
}

impl PrintOpcode<*const PureOperator> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, pop: *const PureOperator) -> Self { print_pure_operator(os, pop) }
}

pub static PURE_OPERATORS: rt::Const<[PureOperator; 76]> = rt::Const::new([
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_and as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32And".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_or as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Or".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_xor as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Xor".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_shl as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Shl".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_shr as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Shr".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_sar as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Sar".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_ror as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Ror".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_clz as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word32Clz".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_and as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64And".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_or as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Or".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_xor as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Xor".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_shl as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Shl".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_shr as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Shr".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_sar as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Sar".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_ror as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Ror".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_ror_lowerable as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64RorLowerable".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Word64Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_mul_high as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32MulHigh".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_less_than as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_less_than_or_equal
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int32LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_less_than as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_less_than_or_equal
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint32LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_less_than as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_less_than_or_equal
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Int64LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_less_than as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_less_than_or_equal
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Uint64LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_float32_to_float64
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeFloat32ToFloat64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_float64_to_int32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeFloat64ToInt32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_float64_to_uint32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeFloat64ToUint32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_int32_to_int64 as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeInt32ToInt64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_uint32_to_float64
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeUint32ToFloat64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_uint32_to_uint64
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"ChangeUint32ToUint64".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::truncate_float64_to_float32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"TruncateFloat64ToFloat32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::truncate_int64_to_int32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"TruncateInt64ToInt32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_abs as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Abs".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_sqrt as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Sqrt".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_less_than as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_less_than_or_equal
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_neg as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float32Neg".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_abs as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Abs".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_add as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Add".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_sub as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Sub".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_mul as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Mul".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_div as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Div".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_mod as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Mod".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_sqrt as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Sqrt".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_max as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Max".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_min as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Min".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_equal as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64Equal".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_less_than as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64LessThan".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_less_than_or_equal
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64LessThanOrEqual".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_extract_low_word32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64ExtractLowWord32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_extract_high_word32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64ExtractHighWord32".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_insert_low_word32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64InsertLowWord32".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_insert_high_word32
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: c"Float64InsertHighWord32".as_ptr(),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_neg as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl MachinePureOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const MACHINE_PURE_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTestVtable {
    pub destroy: unsafe fn(*mut MachinePureOperatorTest),
    pub delete: unsafe fn(*mut MachinePureOperatorTest),
    pub set_up: unsafe fn(*mut MachinePureOperatorTest),
    pub tear_down: unsafe fn(*mut MachinePureOperatorTest),
    pub test_body: unsafe fn(*mut MachinePureOperatorTest),
    pub setup: unsafe fn(*mut MachinePureOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_PURE_OPERATOR_TEST_VTABLE: rt::Const<(rt::VTable<MachinePureOperatorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachinePureOperatorTestVtable {
            destroy: MachinePureOperatorTest::destroy,
            delete: |p0| unsafe {
                MachinePureOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTestPureOperatorsTest {
    pub base: MachinePureOperatorTest,
}

impl MachinePureOperatorTestPureOperatorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        for machine_rep1 in rt::values_in(MACHINE_REPS.p()) {
            let mut machine_rep1_done = false;
            while !machine_rep1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            266,
                            Message::shl_3::<MachineRepresentation>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<13>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"machine_rep1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                machine_rep1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !machine_rep1_done {
                        {
                            rt::local!(
                                machine1 = MachineOperatorBuilder::construct(
                                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                                    ),
                                    machine_rep1,
                                    MachineOperatorBuilder::NO_FLAGS,
                                    AlignmentRequirements::full_unaligned_access_support()
                                )
                            );
                            for machine_rep2 in rt::values_in(MACHINE_REPS.p()) {
                                let mut machine_rep2_done = false;
                                while !machine_rep2_done {
                                    {
                                        rt::local!(gtest_trace_2, ScopedTrace);
                                        {
                                            rt::temp!(t, Message);
                                            ScopedTrace::construct_message(
                                                gtest_trace_2,
                                                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                                268,
                                                Message::shl_3::<MachineRepresentation>(
                                                    Message::shl_i8_array::<4>(
                                                        Message::shl_i8_array::<13>(
                                                            {
                                                                Message::construct(t.p());
                                                                t.live()
                                                            },
                                                            rt::literal(b"machine_rep2\0"),
                                                        ),
                                                        rt::literal(b" = \0"),
                                                    ),
                                                    machine_rep2,
                                                ),
                                            );
                                        }
                                        let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                        while !machine_rep2_done {
                                            {
                                                rt::local!(
                                                    machine2 = MachineOperatorBuilder::construct(
                                                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                                            this as *mut WithZoneMixin<
                                                                WithDefaultPlatformMixinVtable<Test>,
                                                            >
                                                        ),
                                                        machine_rep2,
                                                        MachineOperatorBuilder::NO_FLAGS,
                                                        AlignmentRequirements::full_unaligned_access_support()
                                                    )
                                                );
                                                for pop in rt::values_in(PURE_OPERATORS.p()) {
                                                    let mut pop_done = false;
                                                    while !pop_done {
                                                        {
                                                            rt::local!(gtest_trace_3, ScopedTrace);
                                                            {
                                                                rt::temp!(t, Message);
                                                                ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 270, Message::shl_3::<*const PureOperator>(Message::shl_i8_array::<4>(Message::shl_i8_array::<4>({
                                                                    Message::construct(t.p());
                                                                    t.live()
                                                                }, rt::literal(b"pop\0")), rt::literal(b" = \0")), &raw const pop));
                                                            }
                                                            let _gtest_trace_3 = rt::guard(gtest_trace_3);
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
                                                                    EqHelper::compare::<*const Operator, *const Operator>(
                                                                        &raw mut gtest_ar,
                                                                        c"op1".as_ptr(),
                                                                        c"op2".as_ptr(),
                                                                        &raw const op1,
                                                                        &raw const op2,
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 273, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::compare::<i32, i32>(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_input_count".as_ptr(),
                                                                        c"op1->ValueInputCount()".as_ptr(),
                                                                        &raw const pop.value_input_count,
                                                                        &Operator::value_input_count(op1),
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 274, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::compare::<i32, i32>(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.control_input_count".as_ptr(),
                                                                        c"op1->ControlInputCount()".as_ptr(),
                                                                        &raw const pop.control_input_count,
                                                                        &Operator::control_input_count(op1),
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 275, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::compare::<i32, i32>(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_output_count".as_ptr(),
                                                                        c"op1->ValueOutputCount()".as_ptr(),
                                                                        &raw const pop.value_output_count,
                                                                        &Operator::value_output_count(op1),
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 276, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachinePureOperatorTestPureOperatorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MachinePureOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PureOperators".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_machine_pure_operator_test(),
            SuiteApiResolver::<MachinePureOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver::<MachinePureOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                265,
            ),
            UniquePtrMachinePureOperatorTestPureOperatorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachinePureOperatorTestPureOperatorsTest>>(TestFactoryImplVtable::<MachinePureOperatorTestPureOperatorsTest>::new_machine_pure_operator_test_pure_operators_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachinePureOperatorTestPureOperatorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachinePureOperatorTest::construct(this as *mut MachinePureOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_PURE_OPERATOR_TEST_PURE_OPERATORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MachinePureOperatorTest::destroy(this as *mut MachinePureOperatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTestPureOperatorsTestVtable {
    pub destroy: unsafe fn(*mut MachinePureOperatorTestPureOperatorsTest),
    pub delete: unsafe fn(*mut MachinePureOperatorTestPureOperatorsTest),
    pub set_up: unsafe fn(*mut MachinePureOperatorTestPureOperatorsTest),
    pub tear_down: unsafe fn(*mut MachinePureOperatorTestPureOperatorsTest),
    pub test_body: unsafe fn(*mut MachinePureOperatorTestPureOperatorsTest),
    pub setup: unsafe fn(*mut MachinePureOperatorTestPureOperatorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_PURE_OPERATOR_TEST_PURE_OPERATORS_TEST_VTABLE: rt::Const<(
    rt::VTable<MachinePureOperatorTestPureOperatorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachinePureOperatorTestPureOperatorsTestVtable {
        destroy: MachinePureOperatorTestPureOperatorsTest::destroy,
        delete: |p0| unsafe {
            MachinePureOperatorTestPureOperatorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MachinePureOperatorTestPureOperatorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Optional operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalOperatorEntry {
    pub constructor: rt::MemberFn,
    pub enabling_flag: MachineOperatorBuilderFlag,
    pub constructor_name: *const i8,
    pub value_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
}

pub unsafe fn print_optional_operator_entry(
    os: *mut basic_ostream,
    pop: *const OptionalOperatorEntry,
) -> *mut basic_ostream {
    print_str(os, (*pop).constructor_name)
}

impl PrintOpcode<*const OptionalOperatorEntry> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, pop: *const OptionalOperatorEntry) -> Self {
        print_optional_operator_entry(os, pop)
    }
}

pub static OPTIONAL_OPERATORS: rt::Const<[OptionalOperatorEntry; 7]> = rt::Const::new([
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_round_down as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64RoundDown,
        constructor_name: c"Float64RoundDown".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_round_truncate
                as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64RoundTruncate,
        constructor_name: c"Float64RoundTruncate".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_round_ties_away
                as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64RoundTiesAway,
        constructor_name: c"Float64RoundTiesAway".as_ptr(),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64Select,
        constructor_name: c"Float64Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float32Select,
        constructor_name: c"Float32Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Word32Select,
        constructor_name: c"Word32Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_select as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Word64Select,
        constructor_name: c"Word64Select".as_ptr(),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl MachineOptionalOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIONAL_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn word_rep(this: *mut Self) -> MachineRepresentation { MachineType::PointerRepresentation() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTestVtable {
    pub destroy: unsafe fn(*mut MachineOptionalOperatorTest),
    pub delete: unsafe fn(*mut MachineOptionalOperatorTest),
    pub set_up: unsafe fn(*mut MachineOptionalOperatorTest),
    pub tear_down: unsafe fn(*mut MachineOptionalOperatorTest),
    pub test_body: unsafe fn(*mut MachineOptionalOperatorTest),
    pub setup: unsafe fn(*mut MachineOptionalOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIONAL_OPERATOR_TEST_VTABLE: rt::Const<(rt::VTable<MachineOptionalOperatorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOptionalOperatorTestVtable {
            destroy: MachineOptionalOperatorTest::destroy,
            delete: |p0| unsafe {
                MachineOptionalOperatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTestOptionalOperatorsTest {
    pub base: MachineOptionalOperatorTest,
}

impl MachineOptionalOperatorTestOptionalOperatorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        for pop in rt::values_in(OPTIONAL_OPERATORS.p()) {
            let mut pop_done = false;
            while !pop_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                            326,
                            Message::shl_3::<*const OptionalOperatorEntry>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<4>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"pop\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const pop,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !pop_done {
                        for machine_rep1 in rt::values_in(MACHINE_REPS.p()) {
                            let mut machine_rep1_done = false;
                            while !machine_rep1_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                                            327,
                                            Message::shl_3::<MachineRepresentation>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<13>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"machine_rep1\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                machine_rep1,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !machine_rep1_done {
                                        {
                                            rt::local!(
                                                machine1 = MachineOperatorBuilder::construct(
                                                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                                        this as *mut WithZoneMixin<
                                                            WithDefaultPlatformMixinVtable<Test>,
                                                        >
                                                    ),
                                                    machine_rep1,
                                                    EnumSet::<MachineOperatorBuilderFlag, usize>::from_initializer_list(
                                                        initializer_list::<MachineOperatorBuilderFlag> {
                                                            __begin: &[pop.enabling_flag]
                                                                as *const [MachineOperatorBuilderFlag; 1]
                                                                as *const MachineOperatorBuilderFlag,
                                                            __size: 1
                                                        }
                                                    ),
                                                    AlignmentRequirements::full_unaligned_access_support()
                                                )
                                            );
                                            for machine_rep2 in rt::values_in(MACHINE_REPS.p()) {
                                                let mut machine_rep2_done = false;
                                                while !machine_rep2_done {
                                                    {
                                                        rt::local!(gtest_trace_3, ScopedTrace);
                                                        {
                                                            rt::temp!(t, Message);
                                                            ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 330, Message::shl_3::<MachineRepresentation>(Message::shl_i8_array::<4>(Message::shl_i8_array::<13>({
                                                                Message::construct(t.p());
                                                                t.live()
                                                            }, rt::literal(b"machine_rep2\0")), rt::literal(b" = \0")), machine_rep2));
                                                        }
                                                        let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                        while !machine_rep2_done {
                                                            {
                                                                rt::local!(machine2 = MachineOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>), machine_rep2, EnumSet::<MachineOperatorBuilderFlag, usize>::from_initializer_list(initializer_list::<MachineOperatorBuilderFlag> { __begin: &[pop.enabling_flag] as *const [MachineOperatorBuilderFlag; 1] as *const MachineOperatorBuilderFlag, __size: 1 }), AlignmentRequirements::full_unaligned_access_support()));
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
                                                                    EqHelper::compare::<*const Operator, *const Operator>(
                                                                        &raw mut gtest_ar,
                                                                        c"op1".as_ptr(),
                                                                        c"op2".as_ptr(),
                                                                        &raw const op1,
                                                                        &raw const op2,
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 335, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::compare::<i32, i32>(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_input_count".as_ptr(),
                                                                        c"op1->ValueInputCount()".as_ptr(),
                                                                        &raw const pop.value_input_count,
                                                                        &Operator::value_input_count(op1),
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 336, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::compare::<i32, i32>(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.control_input_count".as_ptr(),
                                                                        c"op1->ControlInputCount()".as_ptr(),
                                                                        &raw const pop.control_input_count,
                                                                        &Operator::control_input_count(op1),
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 337, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                                    EqHelper::compare::<i32, i32>(
                                                                        &raw mut gtest_ar,
                                                                        c"pop.value_output_count".as_ptr(),
                                                                        c"op1->ValueOutputCount()".as_ptr(),
                                                                        &raw const pop.value_output_count,
                                                                        &Operator::value_output_count(op1),
                                                                    );
                                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), 338, AssertionResult::failure_message(&raw const gtest_ar));
                                                                            AssertHelper::assign(t_2.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                rt::local!(machine3 = MachineOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>), MachineOptionalOperatorTest::word_rep(this as *mut MachineOptionalOperatorTest), MachineOperatorBuilder::NO_FLAGS, AlignmentRequirements::full_unaligned_access_support()));
                                                                {
                                                                    rt::scoped!(
                                                                        AssertionResultExpectation,
                                                                        gtest_are_ = AssertionResultExpectation {
                                                                            assertion_result:
                                                                                AssertionResult::from_bool(
                                                                                    pop.constructor
                                                                                        .get::<unsafe fn(
                                                                                        *mut MachineOperatorBuilder,
                                                                                    )
                                                                                        -> OptionalOperator, _>(
                                                                                        machine1
                                                                                    )(
                                                                                        pop.constructor
                                                                                            .adjust(machine1)
                                                                                    )
                                                                                    .is_supported()
                                                                                ),
                                                                            expected_result: true
                                                                        }
                                                                    );
                                                                    if !AssertionResultExpectation::to_bool(
                                                                        &raw const gtest_are_,
                                                                    ) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, basic_string<i8>);
                                                                            rt::temp!(t_3, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), __size: 58, _of: std::marker::PhantomData }, 341, <basic_string<i8>>::to_string_view({
                                                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"(machine1.*pop.constructor)().IsSupported()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                                t_2.live()
                                                                            }));
                                                                            AssertHelper::assign(t_3.live(), a);
                                                                        }
                                                                    }
                                                                }
                                                                {
                                                                    rt::scoped!(
                                                                        AssertionResultExpectation,
                                                                        gtest_are_ = AssertionResultExpectation {
                                                                            assertion_result:
                                                                                AssertionResult::from_bool(
                                                                                    pop.constructor
                                                                                        .get::<unsafe fn(
                                                                                        *mut MachineOperatorBuilder,
                                                                                    )
                                                                                        -> OptionalOperator, _>(
                                                                                        machine3
                                                                                    )(
                                                                                        pop.constructor
                                                                                            .adjust(machine3)
                                                                                    )
                                                                                    .is_supported()
                                                                                ),
                                                                            expected_result: false
                                                                        }
                                                                    );
                                                                    if !AssertionResultExpectation::to_bool(
                                                                        &raw const gtest_are_,
                                                                    ) {
                                                                        {
                                                                            rt::temp!(t, Message);
                                                                            rt::temp!(t_2, basic_string<i8>);
                                                                            rt::temp!(t_3, AssertHelper);
                                                                            Message::construct(t.p());
                                                                            let a = t.live() as *const Message;
                                                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(), __size: 58, _of: std::marker::PhantomData }, 342, <basic_string<i8>>::to_string_view({
                                                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"(machine3.*pop.constructor)().IsSupported()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                                                t_2.live()
                                                                            }));
                                                                            AssertHelper::assign(t_3.live(), a);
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

pub static MACHINE_OPTIONAL_OPERATOR_TEST_OPTIONAL_OPERATORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optional_operator_test_optional_operators_test_test_info() {
    *MACHINE_OPTIONAL_OPERATOR_TEST_OPTIONAL_OPERATORS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptionalOperatorTestOptionalOperatorsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptionalOperatorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OptionalOperators".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_machine_optional_operator_test(),
            SuiteApiResolver::<MachineOptionalOperatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<MachineOptionalOperatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                325,
            ),
            UniquePtrMachineOptionalOperatorTestOptionalOperatorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptionalOperatorTestOptionalOperatorsTest>>(TestFactoryImplVtable::<MachineOptionalOperatorTestOptionalOperatorsTest>::new_machine_optional_operator_test_optional_operators_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptionalOperatorTestOptionalOperatorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOptionalOperatorTest::construct(this as *mut MachineOptionalOperatorTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIONAL_OPERATOR_TEST_OPTIONAL_OPERATORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineOptionalOperatorTest::destroy(this as *mut MachineOptionalOperatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTestOptionalOperatorsTestVtable {
    pub destroy: unsafe fn(*mut MachineOptionalOperatorTestOptionalOperatorsTest),
    pub delete: unsafe fn(*mut MachineOptionalOperatorTestOptionalOperatorsTest),
    pub set_up: unsafe fn(*mut MachineOptionalOperatorTestOptionalOperatorsTest),
    pub tear_down: unsafe fn(*mut MachineOptionalOperatorTestOptionalOperatorsTest),
    pub test_body: unsafe fn(*mut MachineOptionalOperatorTestOptionalOperatorsTest),
    pub setup: unsafe fn(*mut MachineOptionalOperatorTestOptionalOperatorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIONAL_OPERATOR_TEST_OPTIONAL_OPERATORS_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptionalOperatorTestOptionalOperatorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptionalOperatorTestOptionalOperatorsTestVtable {
        destroy: MachineOptionalOperatorTestOptionalOperatorsTest::destroy,
        delete: |p0| unsafe {
            MachineOptionalOperatorTestOptionalOperatorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MachineOptionalOperatorTestOptionalOperatorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineRepresentation::Word32,
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32And()".as_ptr(),
                c"machine.WordAnd()".as_ptr(),
                &MachineOperatorBuilder::word32_and(machine),
                &MachineOperatorBuilder::word_and(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Or()".as_ptr(),
                c"machine.WordOr()".as_ptr(),
                &MachineOperatorBuilder::word32_or(machine),
                &MachineOperatorBuilder::word_or(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        357,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Xor()".as_ptr(),
                c"machine.WordXor()".as_ptr(),
                &MachineOperatorBuilder::word32_xor(machine),
                &MachineOperatorBuilder::word_xor(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Shl()".as_ptr(),
                c"machine.WordShl()".as_ptr(),
                &MachineOperatorBuilder::word32_shl(machine),
                &MachineOperatorBuilder::word_shl(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Shr()".as_ptr(),
                c"machine.WordShr()".as_ptr(),
                &MachineOperatorBuilder::word32_shr(machine),
                &MachineOperatorBuilder::word_shr(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Sar()".as_ptr(),
                c"machine.WordSar()".as_ptr(),
                &MachineOperatorBuilder::word32_sar(machine),
                &MachineOperatorBuilder::word_sar(machine, ShiftKind::Normal),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Ror()".as_ptr(),
                c"machine.WordRor()".as_ptr(),
                &MachineOperatorBuilder::word32_ror(machine),
                &MachineOperatorBuilder::word_ror(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word32Equal()".as_ptr(),
                c"machine.WordEqual()".as_ptr(),
                &MachineOperatorBuilder::word32_equal(machine),
                &MachineOperatorBuilder::word_equal(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Add()".as_ptr(),
                c"machine.IntAdd()".as_ptr(),
                &MachineOperatorBuilder::int32_add(machine),
                &MachineOperatorBuilder::int_add(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Sub()".as_ptr(),
                c"machine.IntSub()".as_ptr(),
                &MachineOperatorBuilder::int32_sub(machine),
                &MachineOperatorBuilder::int_sub(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Mul()".as_ptr(),
                c"machine.IntMul()".as_ptr(),
                &MachineOperatorBuilder::int32_mul(machine),
                &MachineOperatorBuilder::int_mul(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Div()".as_ptr(),
                c"machine.IntDiv()".as_ptr(),
                &MachineOperatorBuilder::int32_div(machine),
                &MachineOperatorBuilder::int_div(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Uint32Div()".as_ptr(),
                c"machine.UintDiv()".as_ptr(),
                &MachineOperatorBuilder::uint32_div(machine),
                &MachineOperatorBuilder::uint_div(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int32Mod()".as_ptr(),
                c"machine.IntMod()".as_ptr(),
                &MachineOperatorBuilder::int32_mod(machine),
                &MachineOperatorBuilder::int_mod(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Uint32Mod()".as_ptr(),
                c"machine.UintMod()".as_ptr(),
                &MachineOperatorBuilder::uint32_mod(machine),
                &MachineOperatorBuilder::uint_mod(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int32LessThan()".as_ptr(),
                c"machine.IntLessThan()".as_ptr(),
                &MachineOperatorBuilder::int32_less_than(machine),
                &MachineOperatorBuilder::int_less_than(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        371,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int32LessThanOrEqual()".as_ptr(),
                c"machine.IntLessThanOrEqual()".as_ptr(),
                &MachineOperatorBuilder::int32_less_than_or_equal(machine),
                &MachineOperatorBuilder::int_less_than_or_equal(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS32_BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_machine_operator_test_pseudo_operators_when_word_size_is32_bit_test_test_info() {
    *MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS32_BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MachineOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PseudoOperatorsWhenWordSizeIs32Bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                354,
            ),
            UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest>,
                >(TestFactoryImplVtable::<
                    MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest,
                >::new_machine_operator_test_pseudo_operators_when_word_size_is32_bit_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS32_BIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTestVtable {
    pub destroy: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest),
    pub delete: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest),
    pub set_up: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest),
    pub tear_down: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest),
    pub test_body: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest),
    pub setup:
        unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS32_BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTestVtable {
        destroy: MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest::destroy,
        delete: |p0| unsafe {
            MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                MachineRepresentation::Word64,
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64And()".as_ptr(),
                c"machine.WordAnd()".as_ptr(),
                &MachineOperatorBuilder::word64_and(machine),
                &MachineOperatorBuilder::word_and(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Or()".as_ptr(),
                c"machine.WordOr()".as_ptr(),
                &MachineOperatorBuilder::word64_or(machine),
                &MachineOperatorBuilder::word_or(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Xor()".as_ptr(),
                c"machine.WordXor()".as_ptr(),
                &MachineOperatorBuilder::word64_xor(machine),
                &MachineOperatorBuilder::word_xor(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Shl()".as_ptr(),
                c"machine.WordShl()".as_ptr(),
                &MachineOperatorBuilder::word64_shl(machine),
                &MachineOperatorBuilder::word_shl(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Shr()".as_ptr(),
                c"machine.WordShr()".as_ptr(),
                &MachineOperatorBuilder::word64_shr(machine),
                &MachineOperatorBuilder::word_shr(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Sar()".as_ptr(),
                c"machine.WordSar()".as_ptr(),
                &MachineOperatorBuilder::word64_sar(machine),
                &MachineOperatorBuilder::word_sar(machine, ShiftKind::Normal),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Ror()".as_ptr(),
                c"machine.WordRor()".as_ptr(),
                &MachineOperatorBuilder::word64_ror(machine),
                &MachineOperatorBuilder::word_ror(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Word64Equal()".as_ptr(),
                c"machine.WordEqual()".as_ptr(),
                &MachineOperatorBuilder::word64_equal(machine),
                &MachineOperatorBuilder::word_equal(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Add()".as_ptr(),
                c"machine.IntAdd()".as_ptr(),
                &MachineOperatorBuilder::int64_add(machine),
                &MachineOperatorBuilder::int_add(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Sub()".as_ptr(),
                c"machine.IntSub()".as_ptr(),
                &MachineOperatorBuilder::int64_sub(machine),
                &MachineOperatorBuilder::int_sub(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Mul()".as_ptr(),
                c"machine.IntMul()".as_ptr(),
                &MachineOperatorBuilder::int64_mul(machine),
                &MachineOperatorBuilder::int_mul(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Div()".as_ptr(),
                c"machine.IntDiv()".as_ptr(),
                &MachineOperatorBuilder::int64_div(machine),
                &MachineOperatorBuilder::int_div(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Uint64Div()".as_ptr(),
                c"machine.UintDiv()".as_ptr(),
                &MachineOperatorBuilder::uint64_div(machine),
                &MachineOperatorBuilder::uint_div(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int64Mod()".as_ptr(),
                c"machine.IntMod()".as_ptr(),
                &MachineOperatorBuilder::int64_mod(machine),
                &MachineOperatorBuilder::int_mod(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Uint64Mod()".as_ptr(),
                c"machine.UintMod()".as_ptr(),
                &MachineOperatorBuilder::uint64_mod(machine),
                &MachineOperatorBuilder::uint_mod(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        392,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int64LessThan()".as_ptr(),
                c"machine.IntLessThan()".as_ptr(),
                &MachineOperatorBuilder::int64_less_than(machine),
                &MachineOperatorBuilder::int_less_than(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"machine.Int64LessThanOrEqual()".as_ptr(),
                c"machine.IntLessThanOrEqual()".as_ptr(),
                &MachineOperatorBuilder::int64_less_than_or_equal(machine),
                &MachineOperatorBuilder::int_less_than_or_equal(machine),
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
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                        394,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS64_BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_machine_operator_test_pseudo_operators_when_word_size_is64_bit_test_test_info() {
    *MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS64_BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MachineOperatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PseudoOperatorsWhenWordSizeIs64Bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/machine-operator-unittest.cc".as_ptr(),
                376,
            ),
            UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest>,
                >(TestFactoryImplVtable::<
                    MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest,
                >::new_machine_operator_test_pseudo_operators_when_word_size_is64_bit_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS64_BIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTestVtable {
    pub destroy: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest),
    pub delete: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest),
    pub set_up: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest),
    pub tear_down: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest),
    pub test_body: unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest),
    pub setup:
        unsafe fn(*mut MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS64_BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTestVtable {
        destroy: MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest::destroy,
        delete: |p0| unsafe {
            MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
