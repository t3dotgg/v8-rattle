// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/machine-operator-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest,
    UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest,
    UniquePtrMachineOptionalOperatorTestOptionalOperatorsTest, UniquePtrMachinePureOperatorTestPureOperatorsTest,
    allocator, make_unique,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::tuple::{TupleCartesianProductHolder, TupleParamGeneratorParamGenerator, make_tuple};
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::machine_operator::{
    AlignmentRequirements, MachineOperatorBuilder, MachineOperatorBuilderFlag, OptionalOperator, ShiftKind,
    StoreRepresentation, load_representation_of, store_representation_of,
};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpShl, Operator};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::test_::unittests::copies::lib::tuple::{
    TupleMachineRepresentationMachineRepresentation, TupleMachineRepresentationMachineType,
    TupleMachineRepresentationParamGeneratorMachineRepresentation,
    TupleMachineRepresentationParamGeneratorWriteBarrierKind, TupleMachineRepresentationWriteBarrierKind,
    get_copy_write_barrier_kind_0, get_copy_write_barrier_kind_1,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_machine_optional_operator_test, get_type_id_machine_pure_operator_test, get_type_id_test_with_zone,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterfaceVtable, expect_eq, expect_eq_2, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    combine, values_in, values_with_2_args,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder, CartesianProductHolderMachineRepresentation, ParamGenerator, TestMetaFactory,
    TestParamInfo, ValueArray, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestWithParam<T, U = TupleMachineRepresentationMachineRepresentation> {
    pub base_with_zone_mixin: TestWithZone,
    pub base_with_param_interface: WithParamInterface<U>,
    pub _of: PhantomData<(T, U)>,
}

rt::derives!([T: Copy, U: Copy] MachineOperatorTestWithParam<T, U>, base_with_zone_mixin: TestWithZone);

impl MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *rt::base_after!(self.p(), TestWithZone, WithParamInterface<TupleMachineRepresentationMachineRepresentation>)
            .m() = WithParamInterface::<TupleMachineRepresentationMachineRepresentation>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_REPRESENTATION_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_REPRESENTATION_VTABLE, 1));
    }
}

impl<T: Copy, U: Copy> MachineOperatorTestWithParam<T, U> {
    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TestWithZone, WithParamInterface<U>).destroy();
        TestWithZone::destroy(self);
    }

    #[inline]
    pub unsafe fn representation(&self) -> MachineRepresentation
    where
        Ptr<U>: Get<MachineRepresentation, T>,
        WithParamInterface<U>: GetParam<U>,
    {
        *<Ptr<U> as Get<MachineRepresentation, T>>::get(<WithParamInterface<U> as GetParam<U>>::get_param())
    }

    #[inline]
    pub unsafe fn get_param(&self) -> Ptr<T>
    where
        Ptr<U>: Get_2<T, MachineRepresentation>,
        WithParamInterface<U>: GetParam<U>,
    {
        <Ptr<U> as Get_2<T, MachineRepresentation>>::get(<WithParamInterface<U> as GetParam<U>>::get_param())
    }
}

pub type MachineLoadOperatorTest = MachineOperatorTestWithParam<MachineType, TupleMachineRepresentationMachineType>;

impl MachineLoadOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *rt::base_after!(self.p(), TestWithZone, WithParamInterface<TupleMachineRepresentationMachineType>).m() =
            WithParamInterface::<TupleMachineRepresentationMachineType>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestWithParamVtable<T, U = TupleMachineRepresentationMachineRepresentation> {
    pub destroy: unsafe fn(*mut MachineOperatorTestWithParam<T, U>),
    pub delete: unsafe fn(*mut MachineOperatorTestWithParam<T, U>),
    pub set_up: unsafe fn(*mut MachineOperatorTestWithParam<T, U>),
    pub tear_down: unsafe fn(*mut MachineOperatorTestWithParam<T, U>),
    pub test_body: unsafe fn(*mut MachineOperatorTestWithParam<T, U>),
    pub setup: unsafe fn(*mut MachineOperatorTestWithParam<T, U>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<(T, U)>,
}

pub static MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<MachineOperatorTestWithParamVtable<TupleMachineRepresentationWriteBarrierKind>>,
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineOperatorTestWithParamVtable::<
            TupleMachineRepresentationWriteBarrierKind,
            TupleMachineRepresentationMachineRepresentation,
        > {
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
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>,
            base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>,
                        base_with_param_interface
                    ))
                    .cast::<MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>,
                        base_with_param_interface
                    ))
                    .cast::<MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>,
                            base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type MachineLoadOperatorTestVtable =
    MachineOperatorTestWithParamVtable<MachineType, TupleMachineRepresentationMachineType>;

pub static MACHINE_OPERATOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<MachineLoadOperatorTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineLoadOperatorTestVtable {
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
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MachineLoadOperatorTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineLoadOperatorTest, base_with_param_interface))
                    .cast::<MachineLoadOperatorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineLoadOperatorTest, base_with_param_interface))
                    .cast::<MachineLoadOperatorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub trait GetParam<T>: Sized {
    unsafe fn get_param() -> Ptr<T>;
}

pub trait Get<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait Get_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp1>;
}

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
    pub base: MachineLoadOperatorTest,
}

rt::derives!(MachineLoadOperatorTestInstancesAreGloballySharedTest, base: MachineLoadOperatorTest);

impl MachineLoadOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine1 = MachineOperatorBuilder::construct(
                TestWithZone::zone(self),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            machine2 = MachineOperatorBuilder::construct(
                TestWithZone::zone(self),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine1.Load(GetParam())".p(), c"machine2.Load(GetParam())".p(), Ptr::to(&mut machine1.load(*self.get_param())), Ptr::to(&mut machine2.load(*self.get_param()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                    60,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = MachineLoadOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl MachineLoadOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineLoadOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_load_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineLoadOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        57,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineLoadOperatorTest".p(),
                c"InstancesAreGloballyShared".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>())
                        .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        57,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineLoadOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineLoadOperatorTestInstancesAreGloballySharedTestVtable {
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
            MachineLoadOperatorTestInstancesAreGloballySharedTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineLoadOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MachineLoadOperatorTestInstancesAreGloballySharedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineLoadOperatorTestInstancesAreGloballySharedTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MachineLoadOperatorTestInstancesAreGloballySharedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MachineLoadOperatorTestInstancesAreGloballySharedTest,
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
pub struct MachineLoadOperatorTestNumberOfInputsAndOutputsTest {
    pub base: MachineLoadOperatorTest,
}

rt::derives!(MachineLoadOperatorTestNumberOfInputsAndOutputsTest, base: MachineLoadOperatorTest);

impl MachineLoadOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                TestWithZone::zone(self),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        let op = machine.load(*self.get_param());
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"2",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            68
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"1",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            69
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.control_input_count()),
            i32,
            i32,
            c"1",
            c"op->ControlInputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            70
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"4",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            71
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"1",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            73
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"1",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            74
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"0",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            75
        );
    }
}

pub static MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_load_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MachineLoadOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl MachineLoadOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineLoadOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_load_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineLoadOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        64,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineLoadOperatorTest".p(),
                c"NumberOfInputsAndOutputs".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>())
                        .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        64,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineLoadOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineLoadOperatorTestNumberOfInputsAndOutputsTestVtable {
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
        offset_to_top: -(offset_of!(MachineLoadOperatorTestNumberOfInputsAndOutputsTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MachineLoadOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MachineLoadOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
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
pub struct MachineLoadOperatorTestOpcodeIsCorrectTest {
    pub base: MachineLoadOperatorTest,
}

rt::derives!(MachineLoadOperatorTestOpcodeIsCorrectTest, base: MachineLoadOperatorTest);

impl MachineLoadOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                TestWithZone::zone(self),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        expect_eq_2!(
            Ptr::to(&mut IrOpcodeValue::Load),
            Ptr::to(&mut machine.load(*self.get_param()).opcode()),
            IrOpcodeValue,
            u16,
            c"IrOpcode::kLoad",
            c"machine.Load(GetParam())->opcode()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            81
        );
    }
}

pub static MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_load_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MachineLoadOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl MachineLoadOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineLoadOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_load_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineLoadOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        79,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineLoadOperatorTest".p(),
                c"OpcodeIsCorrect".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>())
                        .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        79,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineLoadOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineLoadOperatorTestOpcodeIsCorrectTestVtable {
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
        offset_to_top: -(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<MachineLoadOperatorTestOpcodeIsCorrectTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                    .cast::<MachineLoadOperatorTestOpcodeIsCorrectTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestOpcodeIsCorrectTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoadOperatorTestParameterIsCorrectTest {
    pub base: MachineLoadOperatorTest,
}

rt::derives!(MachineLoadOperatorTestParameterIsCorrectTest, base: MachineLoadOperatorTest);

impl MachineLoadOperatorTestParameterIsCorrectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                TestWithZone::zone(self),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        expect_eq_2!(
            self.get_param(),
            Ptr::to(&mut load_representation_of(machine.load(*self.get_param()))),
            MachineType,
            MachineType,
            c"GetParam()",
            c"LoadRepresentationOf(machine.Load(GetParam()))",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            87
        );
    }
}

pub static MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_load_operator_test_parameter_is_correct_test_gtest_registering_dummy() {
    *MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MachineLoadOperatorTestParameterIsCorrectTest::add_to_registry();
}

impl MachineLoadOperatorTestParameterIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineLoadOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_load_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineLoadOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        85,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineLoadOperatorTest".p(),
                c"ParameterIsCorrect".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>())
                        .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineType>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        85,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineLoadOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineLoadOperatorTestParameterIsCorrectTestVtable {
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
        offset_to_top: -(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface))
                    .cast::<MachineLoadOperatorTestParameterIsCorrectTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface))
                    .cast::<MachineLoadOperatorTestParameterIsCorrectTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MachineLoadOperatorTestParameterIsCorrectTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_machine_operator_test_machine_load_operator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<TupleMachineRepresentationMachineType>,
) {
    gtest_machine_operator_test_machine_load_operator_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_machine_operator_test_machine_load_operator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<TupleMachineRepresentationMachineType>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleCartesianProductHolder<CartesianProductHolderMachineRepresentation>);
        {
            rt::temp!(t_2, ParamGenerator<MachineRepresentation>);
            values_in::<MachineRepresentation, 2>(t_2.p(), MACHINE_REPS.p());
            let a = t_2.live();
            rt::temp!(t_3, ParamGenerator<MachineType>);
            values_in::<MachineType, 11>(t_3.p(), MACHINE_TYPES_FOR_ACCESS.p());
            rt::temp!(t_4, CartesianProductHolderMachineRepresentation);
            combine::<
                ParamGenerator<MachineType>,
                TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>,
                _,
            >(t_4.p(), a, t_3.live());
            make_tuple(t.p(), t_4.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name_2(ret, *info);
}

pub unsafe fn gtest_machine_operator_test_machine_load_operator_test_eval_generator_plain(
    p0: *mut ParamGenerator<TupleMachineRepresentationMachineType>,
) {
    gtest_machine_operator_test_machine_load_operator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_machine_operator_test_machine_load_operator_test_eval_generator_(
    ret: Ptr<ParamGenerator<TupleMachineRepresentationMachineType>>,
) {
    rt::temp!(t, ParamGenerator<MachineRepresentation>);
    values_in::<MachineRepresentation, 2>(t.p(), MACHINE_REPS.p());
    let a = t.live();
    rt::temp!(t_2, ParamGenerator<MachineType>);
    values_in::<MachineType, 11>(t_2.p(), MACHINE_TYPES_FOR_ACCESS.p());
    rt::temp!(t_3, CartesianProductHolderMachineRepresentation);
    combine::<
        ParamGenerator<MachineType>,
        TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>,
        _,
    >(t_3.p(), a, t_2.live());
    t_3.live().to_param_generator_2(ret);
}

pub static GTEST_MACHINE_OPERATOR_TEST_MACHINE_LOAD_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_machine_operator_test_machine_load_operator_test_dummy() {
    *GTEST_MACHINE_OPERATOR_TEST_MACHINE_LOAD_OPERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_load_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineLoadOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        93,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"MachineOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_machine_operator_test_machine_load_operator_test_eval_generator_plain),
                Some(gtest_machine_operator_test_machine_load_operator_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                93,
            )
    };
}

// -----------------------------------------------------------------------------
// Store operator.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTest {
    pub base: MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>,
}

rt::derives!(MachineStoreOperatorTest, base: MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>);

impl MachineStoreOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        <MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        <MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>>::destroy(self);
    }

    #[inline]
    pub unsafe fn get_param(&self) -> StoreRepresentation {
        StoreRepresentation::new(
            *get_copy_write_barrier_kind_0(
                <MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>>::get_param(self),
            ),
            *get_copy_write_barrier_kind_1(
                <MachineOperatorTestWithParam<TupleMachineRepresentationWriteBarrierKind>>::get_param(self),
            ),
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineStoreOperatorTestVtable {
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
        offset_to_top: -(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface))
                    .cast::<MachineStoreOperatorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface))
                    .cast::<MachineStoreOperatorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MachineStoreOperatorTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineStoreOperatorTestInstancesAreGloballySharedTest {
    pub base: MachineStoreOperatorTest,
}

rt::derives!(MachineStoreOperatorTestInstancesAreGloballySharedTest, base: MachineStoreOperatorTest);

impl MachineStoreOperatorTestInstancesAreGloballySharedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine1 = MachineOperatorBuilder::construct(
                self.zone(),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            machine2 = MachineOperatorBuilder::construct(
                self.zone(),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine1.Store(GetParam())".p(), c"machine2.Store(GetParam())".p(), Ptr::to(&mut machine1.store(self.get_param())), Ptr::to(&mut machine2.store(self.get_param()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                    118,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_instances_are_globally_shared_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MachineStoreOperatorTestInstancesAreGloballySharedTest::add_to_registry();
}

impl MachineStoreOperatorTestInstancesAreGloballySharedTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineStoreOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_store_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineStoreOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        115,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineStoreOperatorTest".p(),
                c"InstancesAreGloballyShared".p(),
                rt::new_at(
                    rt::operator_new(
                        size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    )
                    .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineRepresentation>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        115,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineStoreOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineStoreOperatorTestInstancesAreGloballySharedTestVtable {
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
            MachineStoreOperatorTestInstancesAreGloballySharedTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineStoreOperatorTestInstancesAreGloballySharedTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<MachineStoreOperatorTestInstancesAreGloballySharedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineStoreOperatorTestInstancesAreGloballySharedTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<MachineStoreOperatorTestInstancesAreGloballySharedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MachineStoreOperatorTestInstancesAreGloballySharedTest,
                            base.base.base_with_param_interface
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
pub struct MachineStoreOperatorTestNumberOfInputsAndOutputsTest {
    pub base: MachineStoreOperatorTest,
}

rt::derives!(MachineStoreOperatorTestNumberOfInputsAndOutputsTest, base: MachineStoreOperatorTest);

impl MachineStoreOperatorTestNumberOfInputsAndOutputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        let op = machine.store(self.get_param());
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut op.value_input_count()),
            i32,
            i32,
            c"3",
            c"op->ValueInputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            126
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_input_count()),
            i32,
            i32,
            c"1",
            c"op->EffectInputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            127
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.control_input_count()),
            i32,
            i32,
            c"1",
            c"op->ControlInputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            128
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut OperatorProperties::get_total_input_count(op)),
            i32,
            i32,
            c"5",
            c"OperatorProperties::GetTotalInputCount(op)",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            129
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.value_output_count()),
            i32,
            i32,
            c"0",
            c"op->ValueOutputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            131
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut op.effect_output_count()),
            i32,
            i32,
            c"1",
            c"op->EffectOutputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            132
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut op.control_output_count()),
            i32,
            i32,
            c"0",
            c"op->ControlOutputCount()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            133
        );
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_number_of_inputs_and_outputs_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MachineStoreOperatorTestNumberOfInputsAndOutputsTest::add_to_registry();
}

impl MachineStoreOperatorTestNumberOfInputsAndOutputsTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineStoreOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_store_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineStoreOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        122,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineStoreOperatorTest".p(),
                c"NumberOfInputsAndOutputs".p(),
                rt::new_at(
                    rt::operator_new(
                        size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    )
                    .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineRepresentation>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        122,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineStoreOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineStoreOperatorTestNumberOfInputsAndOutputsTestVtable {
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
            MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<MachineStoreOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<MachineStoreOperatorTestNumberOfInputsAndOutputsTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
                            base.base.base_with_param_interface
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
pub struct MachineStoreOperatorTestOpcodeIsCorrectTest {
    pub base: MachineStoreOperatorTest,
}

rt::derives!(MachineStoreOperatorTestOpcodeIsCorrectTest, base: MachineStoreOperatorTest);

impl MachineStoreOperatorTestOpcodeIsCorrectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        expect_eq_2!(
            Ptr::to(&mut IrOpcodeValue::Store),
            Ptr::to(&mut machine.store(self.get_param()).opcode()),
            IrOpcodeValue,
            u16,
            c"IrOpcode::kStore",
            c"machine.Store(GetParam())->opcode()",
            c"../../test/unittests/compiler/machine-operator-unittest.cc",
            139
        );
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_opcode_is_correct_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MachineStoreOperatorTestOpcodeIsCorrectTest::add_to_registry();
}

impl MachineStoreOperatorTestOpcodeIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineStoreOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_store_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineStoreOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        137,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineStoreOperatorTest".p(),
                c"OpcodeIsCorrect".p(),
                rt::new_at(
                    rt::operator_new(
                        size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    )
                    .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineRepresentation>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        137,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineStoreOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineStoreOperatorTestOpcodeIsCorrectTestVtable {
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
        offset_to_top: -(offset_of!(MachineStoreOperatorTestOpcodeIsCorrectTest, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineStoreOperatorTestOpcodeIsCorrectTest, base.base.base_with_param_interface))
                    .cast::<MachineStoreOperatorTestOpcodeIsCorrectTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MachineStoreOperatorTestOpcodeIsCorrectTest, base.base.base_with_param_interface))
                    .cast::<MachineStoreOperatorTestOpcodeIsCorrectTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MachineStoreOperatorTestOpcodeIsCorrectTest,
                            base.base.base_with_param_interface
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
pub struct MachineStoreOperatorTestParameterIsCorrectTest {
    pub base: MachineStoreOperatorTest,
}

rt::derives!(MachineStoreOperatorTestParameterIsCorrectTest, base: MachineStoreOperatorTest);

impl MachineStoreOperatorTestParameterIsCorrectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                self.representation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_4::<StoreRepresentation>(c"GetParam()".p(), c"StoreRepresentationOf(machine.Store(GetParam()))".p(), Ptr::to(&mut self.get_param()), store_representation_of(machine.store(self.get_param()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                    145,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_machine_store_operator_test_parameter_is_correct_test_gtest_registering_dummy() {
    *MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MachineStoreOperatorTestParameterIsCorrectTest::add_to_registry();
}

impl MachineStoreOperatorTestParameterIsCorrectTest {
    #[inline]
    pub unsafe fn destroy(&self) { MachineStoreOperatorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_store_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineStoreOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        143,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MachineStoreOperatorTest".p(),
                c"ParameterIsCorrect".p(),
                rt::new_at(
                    rt::operator_new(
                        size_of::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    )
                    .cast::<TestMetaFactory<Self, TupleMachineRepresentationMachineRepresentation>>(),
                    TestMetaFactory::<Self, TupleMachineRepresentationMachineRepresentation>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        143,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MachineStoreOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineStoreOperatorTestParameterIsCorrectTestVtable {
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
        offset_to_top: -(offset_of!(MachineStoreOperatorTestParameterIsCorrectTest, base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineStoreOperatorTestParameterIsCorrectTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<MachineStoreOperatorTestParameterIsCorrectTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MachineStoreOperatorTestParameterIsCorrectTest,
                        base.base.base_with_param_interface
                    ))
                    .cast::<MachineStoreOperatorTestParameterIsCorrectTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MachineStoreOperatorTestParameterIsCorrectTest,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_machine_operator_test_machine_store_operator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<TupleMachineRepresentationMachineRepresentation>,
) {
    gtest_machine_operator_test_machine_store_operator_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_machine_operator_test_machine_store_operator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<TupleMachineRepresentationMachineRepresentation>>,
) {
    if always_false() {
        let mut t = rt::room!(
            TupleCartesianProductHolder<
                CartesianProductHolder<TupleMachineRepresentationParamGeneratorMachineRepresentation>,
            >
        );
        {
            rt::temp!(t_2, ParamGenerator<MachineRepresentation>);
            rt::temp!(t_4, ParamGenerator<MachineRepresentation>);
            let mut t_5 = rt::room!(ValueArray<FlatTuple<WriteBarrierKind>>);
            values_in::<MachineRepresentation, 2>(t_2.p(), MACHINE_REPS.p());
            let a = t_2.live();
            values_in::<MachineRepresentation, 7>(t_4.p(), REPRESENTATIONS_FOR_STORE.p());
            rt::temp!(t_3, CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>);
            combine::<
                ValueArray<FlatTuple<WriteBarrierKind>>,
                TupleMachineRepresentationParamGeneratorWriteBarrierKind,
                Ptr<ParamGenerator<MachineRepresentation>>,
            >(t_3.p(), t_4.live(), {
                t_5 = values_with_2_args(WriteBarrierKind::NoWriteBarrier, WriteBarrierKind::FullWriteBarrier);
                t_5.p()
            });
            rt::temp!(t_6, CartesianProductHolder<TupleMachineRepresentationParamGeneratorMachineRepresentation>);
            combine::<
                CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
                TupleMachineRepresentationParamGeneratorMachineRepresentation,
                _,
            >(t_6.p(), a, t_3.live());
            make_tuple(t.p(), t_6.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name_2(ret, *info);
}

pub unsafe fn gtest_machine_operator_test_machine_store_operator_test_eval_generator_plain(
    p0: *mut ParamGenerator<TupleMachineRepresentationMachineRepresentation>,
) {
    gtest_machine_operator_test_machine_store_operator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_machine_operator_test_machine_store_operator_test_eval_generator_(
    ret: Ptr<ParamGenerator<TupleMachineRepresentationMachineRepresentation>>,
) {
    rt::temp!(t, ParamGenerator<MachineRepresentation>);
    rt::temp!(t_2, ParamGenerator<MachineRepresentation>);
    let mut t_4 = rt::room!(ValueArray<FlatTuple<WriteBarrierKind>>);
    values_in::<MachineRepresentation, 2>(t.p(), MACHINE_REPS.p());
    let a = t.live();
    values_in::<MachineRepresentation, 7>(t_2.p(), REPRESENTATIONS_FOR_STORE.p());
    rt::temp!(t_3, CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>);
    combine::<
        ValueArray<FlatTuple<WriteBarrierKind>>,
        TupleMachineRepresentationParamGeneratorWriteBarrierKind,
        Ptr<ParamGenerator<MachineRepresentation>>,
    >(t_3.p(), t_2.live(), {
        t_4 = values_with_2_args(WriteBarrierKind::NoWriteBarrier, WriteBarrierKind::FullWriteBarrier);
        t_4.p()
    });
    rt::temp!(t_5, CartesianProductHolder<TupleMachineRepresentationParamGeneratorMachineRepresentation>);
    combine::<
        CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
        TupleMachineRepresentationParamGeneratorMachineRepresentation,
        _,
    >(t_5.p(), a, t_3.live());
    t_5.live().to_param_generator::<MachineRepresentation, TupleMachineRepresentationWriteBarrierKind, _>(ret);
}

pub static GTEST_MACHINE_OPERATOR_TEST_MACHINE_STORE_OPERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_machine_operator_test_machine_store_operator_test_dummy() {
    *GTEST_MACHINE_OPERATOR_TEST_MACHINE_STORE_OPERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_store_operator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"MachineStoreOperatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        154,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"MachineOperatorTest".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_machine_operator_test_machine_store_operator_test_eval_generator_plain),
                Some(gtest_machine_operator_test_machine_store_operator_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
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
    pub constructor_name: Ptr<i8>,
    pub value_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
}

pub unsafe fn print_pure_operator(os: Ptr<ostream>, pop: Ptr<PureOperator>) -> Ptr<ostream> {
    print_str(os, pop.constructor_name)
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<PureOperator>>: op_shl(os: Self, pop: Ptr<PureOperator>) -> Self = print_pure_operator);

pub static PURE_OPERATORS: rt::Const<[PureOperator; 76]> = rt::Const::new([
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_and_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32And".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_or_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Or".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_xor_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Xor".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_shl_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Shl".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_shr_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Shr".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_sar_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Sar".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_ror_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Ror".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_equal_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Equal".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_clz_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word32Clz".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_and_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64And".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_or_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64Or".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_xor_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64Xor".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_shl_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64Shl".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_shr_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64Shr".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_sar_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64Sar".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_ror_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64Ror".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_ror_lowerable_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64RorLowerable".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_equal_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Word64Equal".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_add_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32Add".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_sub_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32Sub".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_mul_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32Mul".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_mul_high_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32MulHigh".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_div_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32Div".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_div_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint32Div".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_mod_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32Mod".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_mod_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint32Mod".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_less_than_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32LessThan".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int32_less_than_or_equal_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int32LessThanOrEqual".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_less_than_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint32LessThan".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint32_less_than_or_equal_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint32LessThanOrEqual".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_add_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int64Add".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_sub_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int64Sub".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_mul_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int64Mul".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_div_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int64Div".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_div_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint64Div".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_mod_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int64Mod".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_mod_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint64Mod".as_ptr()),
        value_input_count: 2,
        control_input_count: 1,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_less_than_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int64LessThan".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::int64_less_than_or_equal_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Int64LessThanOrEqual".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_less_than_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint64LessThan".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::uint64_less_than_or_equal_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Uint64LessThanOrEqual".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_float32_to_float64_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"ChangeFloat32ToFloat64".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_float64_to_int32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"ChangeFloat64ToInt32".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_float64_to_uint32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"ChangeFloat64ToUint32".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_int32_to_int64_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"ChangeInt32ToInt64".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_uint32_to_float64_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"ChangeUint32ToFloat64".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::change_uint32_to_uint64_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"ChangeUint32ToUint64".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::truncate_float64_to_float32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"TruncateFloat64ToFloat32".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::truncate_int64_to_int32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"TruncateInt64ToInt32".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_abs_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Abs".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_add_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Add".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_sub_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Sub".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_mul_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Mul".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_div_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Div".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_sqrt_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Sqrt".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_equal_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Equal".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_less_than_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32LessThan".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_less_than_or_equal_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32LessThanOrEqual".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_neg_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float32Neg".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_abs_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Abs".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_add_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Add".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_sub_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Sub".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_mul_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Mul".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_div_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Div".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_mod_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Mod".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_sqrt_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Sqrt".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_max_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Max".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_min_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Min".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_equal_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Equal".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_less_than_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64LessThan".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_less_than_or_equal_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64LessThanOrEqual".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_extract_low_word32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64ExtractLowWord32".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_extract_high_word32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64ExtractHighWord32".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_insert_low_word32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64InsertLowWord32".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_insert_high_word32_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64InsertHighWord32".as_ptr()),
        value_input_count: 2,
        control_input_count: 0,
        value_output_count: 1,
    },
    PureOperator {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_neg_plain as unsafe fn(*mut MachineOperatorBuilder) -> *const Operator,
        ),
        constructor_name: Ptr::new(c"Float64Neg".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTest {
    pub base: TestWithZone,
}

rt::derives!(MachinePureOperatorTest, base: TestWithZone);

impl MachinePureOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACHINE_PURE_OPERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: MachinePureOperatorTestVtable {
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
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachinePureOperatorTestPureOperatorsTest {
    pub base: MachinePureOperatorTest,
}

rt::derives!(MachinePureOperatorTestPureOperatorsTest, base: MachinePureOperatorTest);

impl MachinePureOperatorTestPureOperatorsTest {
    pub unsafe fn test_body(&self) {
        for machine_rep1 in rt::values_in(MACHINE_REPS.p()) {
            let mut machine_rep1_done = false;
            while !machine_rep1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        266,
                        t.shl_i8_array::<13>(Ptr::new(rt::literal(b"machine_rep1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(machine_rep1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !machine_rep1_done {
                    {
                        rt::local!(
                            machine1 = MachineOperatorBuilder::construct(
                                self.zone(),
                                machine_rep1,
                                MachineOperatorBuilder::NO_FLAGS,
                                AlignmentRequirements::full_unaligned_access_support()
                            )
                        );
                        for machine_rep2 in rt::values_in(MACHINE_REPS.p()) {
                            let mut machine_rep2_done = false;
                            while !machine_rep2_done {
                                rt::local!(gtest_trace_2, ScopedTrace);
                                {
                                    rt::object!(t = Message::construct());
                                    gtest_trace_2.construct_message(
                                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                        268,
                                        t.shl_i8_array::<13>(Ptr::new(rt::literal(b"machine_rep2\0")))
                                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                            .shl_2(machine_rep2),
                                    );
                                }
                                let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                while !machine_rep2_done {
                                    {
                                        rt::local!(
                                            machine2 = MachineOperatorBuilder::construct(
                                                self.zone(),
                                                machine_rep2,
                                                MachineOperatorBuilder::NO_FLAGS,
                                                AlignmentRequirements::full_unaligned_access_support()
                                            )
                                        );
                                        for pop in rt::values_in(PURE_OPERATORS.p()) {
                                            let mut pop_done = false;
                                            while !pop_done {
                                                rt::local!(gtest_trace_3, ScopedTrace);
                                                {
                                                    rt::object!(t = Message::construct());
                                                    gtest_trace_3.construct_message(
                                                        c"../../test/unittests/compiler/machine-operator-unittest.cc"
                                                            .p(),
                                                        270,
                                                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"pop\0")))
                                                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                            .shl_2(pop.p()),
                                                    );
                                                }
                                                let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                while !pop_done {
                                                    {
                                                        let op1 = Ptr::new(pop.constructor.get::<unsafe fn(
                                                            *mut MachineOperatorBuilder,
                                                        )
                                                            -> *const Operator, _>(
                                                            machine1
                                                        )(
                                                            pop.constructor.adjust(machine1).raw()
                                                        ));
                                                        let op2 = Ptr::new(pop.constructor.get::<unsafe fn(
                                                            *mut MachineOperatorBuilder,
                                                        )
                                                            -> *const Operator, _>(
                                                            machine2
                                                        )(
                                                            pop.constructor.adjust(machine2).raw()
                                                        ));
                                                        {
                                                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"op1".p(), c"op2".p(), op1.p(), op2.p()));
                                                            if !gtest_ar.to_bool() {
                                                                rt::object!(t = Message::construct());
                                                                rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 273, gtest_ar.failure_message()));
                                                                t_2.assign(t);
                                                            }
                                                        }
                                                        expect_eq!(pop.value_input_count.p(), Ptr::to(&mut op1.value_input_count()), i32, i32, c"pop.value_input_count", c"op1->ValueInputCount()", c"../../test/unittests/compiler/machine-operator-unittest.cc", 274);
                                                        expect_eq!(pop.control_input_count.p(), Ptr::to(&mut op1.control_input_count()), i32, i32, c"pop.control_input_count", c"op1->ControlInputCount()", c"../../test/unittests/compiler/machine-operator-unittest.cc", 275);
                                                        expect_eq_2!(pop.value_output_count.p(), Ptr::to(&mut op1.value_output_count()), i32, i32, c"pop.value_output_count", c"op1->ValueOutputCount()", c"../../test/unittests/compiler/machine-operator-unittest.cc", 276);
                                                    }
                                                    pop_done = true;
                                                }
                                            }
                                        }
                                    }
                                    machine_rep2_done = true;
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

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachinePureOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"PureOperators".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 265)).0), get_type_id_machine_pure_operator_test(), SuiteApiResolver::<MachinePureOperatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 265), SuiteApiResolver::<MachinePureOperatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 265), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachinePureOperatorTestPureOperatorsTest>(TestFactoryImpl::<MachinePureOperatorTestPureOperatorsTest>::new_machine_pure_operator_test_pure_operators_test())).0).release().cast())
    };
}

impl MachinePureOperatorTestPureOperatorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MachinePureOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_PURE_OPERATOR_TEST_PURE_OPERATORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MachinePureOperatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MachinePureOperatorTestPureOperatorsTestVtable {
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
},));

// Optional operators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalOperatorEntry {
    pub constructor: rt::MemberFn,
    pub enabling_flag: MachineOperatorBuilderFlag,
    pub constructor_name: Ptr<i8>,
    pub value_input_count: i32,
    pub control_input_count: i32,
    pub value_output_count: i32,
}

pub unsafe fn print_optional_operator_entry(os: Ptr<ostream>, pop: Ptr<OptionalOperatorEntry>) -> Ptr<ostream> {
    print_str(os, pop.constructor_name)
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<OptionalOperatorEntry>>: op_shl(os: Self, pop: Ptr<OptionalOperatorEntry>) -> Self = print_optional_operator_entry);

pub static OPTIONAL_OPERATORS: rt::Const<[OptionalOperatorEntry; 7]> = rt::Const::new([
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_round_down_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64RoundDown,
        constructor_name: Ptr::new(c"Float64RoundDown".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_round_truncate_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64RoundTruncate,
        constructor_name: Ptr::new(c"Float64RoundTruncate".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_round_ties_away_plain
                as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64RoundTiesAway,
        constructor_name: Ptr::new(c"Float64RoundTiesAway".as_ptr()),
        value_input_count: 1,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float64_select_plain as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float64Select,
        constructor_name: Ptr::new(c"Float64Select".as_ptr()),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::float32_select_plain as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Float32Select,
        constructor_name: Ptr::new(c"Float32Select".as_ptr()),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word32_select_plain as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Word32Select,
        constructor_name: Ptr::new(c"Word32Select".as_ptr()),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
    OptionalOperatorEntry {
        constructor: rt::MemberFn::new(
            MachineOperatorBuilder::word64_select_plain as unsafe fn(*mut MachineOperatorBuilder) -> OptionalOperator,
        ),
        enabling_flag: MachineOperatorBuilderFlag::Word64Select,
        constructor_name: Ptr::new(c"Word64Select".as_ptr()),
        value_input_count: 3,
        control_input_count: 0,
        value_output_count: 1,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTest {
    pub base: TestWithZone,
}

rt::derives!(MachineOptionalOperatorTest, base: TestWithZone);

impl MachineOptionalOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACHINE_OPTIONAL_OPERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn word_rep(&self) -> MachineRepresentation { MachineType::PointerRepresentation() }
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
        type_info: ptr::null(),
        slots: MachineOptionalOperatorTestVtable {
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
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptionalOperatorTestOptionalOperatorsTest {
    pub base: MachineOptionalOperatorTest,
}

rt::derives!(MachineOptionalOperatorTestOptionalOperatorsTest, base: MachineOptionalOperatorTest);

impl MachineOptionalOperatorTestOptionalOperatorsTest {
    pub unsafe fn test_body(&self) {
        for pop in rt::values_in(OPTIONAL_OPERATORS.p()) {
            let mut pop_done = false;
            while !pop_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        326,
                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"pop\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(pop.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !pop_done {
                    for machine_rep1 in rt::values_in(MACHINE_REPS.p()) {
                        let mut machine_rep1_done = false;
                        while !machine_rep1_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                    327,
                                    t.shl_i8_array::<13>(Ptr::new(rt::literal(b"machine_rep1\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(machine_rep1),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !machine_rep1_done {
                                {
                                    rt::local!(
                                        machine1 = MachineOperatorBuilder::construct(
                                            self.zone(),
                                            machine_rep1,
                                            EnumSet::<MachineOperatorBuilderFlag, usize>::from_initializer_list(
                                                initializer_list::of(&[pop.enabling_flag])
                                            ),
                                            AlignmentRequirements::full_unaligned_access_support()
                                        )
                                    );
                                    for machine_rep2 in rt::values_in(MACHINE_REPS.p()) {
                                        let mut machine_rep2_done = false;
                                        while !machine_rep2_done {
                                            rt::local!(gtest_trace_3, ScopedTrace);
                                            {
                                                rt::object!(t = Message::construct());
                                                gtest_trace_3.construct_message(
                                                    c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                                                    330,
                                                    t.shl_i8_array::<13>(Ptr::new(rt::literal(b"machine_rep2\0")))
                                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                                        .shl_2(machine_rep2),
                                                );
                                            }
                                            let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                            while !machine_rep2_done {
                                                {
                                                    rt::local!(machine2 = MachineOperatorBuilder::construct(self.zone(), machine_rep2, EnumSet::<MachineOperatorBuilderFlag, usize>::from_initializer_list(initializer_list::of(&[pop.enabling_flag])), AlignmentRequirements::full_unaligned_access_support()));
                                                    let op1 = pop.constructor.get::<unsafe fn(
                                                        *mut MachineOperatorBuilder,
                                                    )
                                                        -> OptionalOperator, _>(
                                                        machine1
                                                    )(
                                                        pop.constructor.adjust(machine1).raw()
                                                    )
                                                    .op();
                                                    let op2 = pop.constructor.get::<unsafe fn(
                                                        *mut MachineOperatorBuilder,
                                                    )
                                                        -> OptionalOperator, _>(
                                                        machine2
                                                    )(
                                                        pop.constructor.adjust(machine2).raw()
                                                    )
                                                    .op();
                                                    {
                                                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"op1".p(), c"op2".p(), op1.p(), op2.p()));
                                                        if !gtest_ar.to_bool() {
                                                            rt::object!(t = Message::construct());
                                                            rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 335, gtest_ar.failure_message()));
                                                            t_2.assign(t);
                                                        }
                                                    }
                                                    expect_eq!(
                                                        pop.value_input_count.p(),
                                                        Ptr::to(&mut op1.value_input_count()),
                                                        i32,
                                                        i32,
                                                        c"pop.value_input_count",
                                                        c"op1->ValueInputCount()",
                                                        c"../../test/unittests/compiler/machine-operator-unittest.cc",
                                                        336
                                                    );
                                                    expect_eq!(
                                                        pop.control_input_count.p(),
                                                        Ptr::to(&mut op1.control_input_count()),
                                                        i32,
                                                        i32,
                                                        c"pop.control_input_count",
                                                        c"op1->ControlInputCount()",
                                                        c"../../test/unittests/compiler/machine-operator-unittest.cc",
                                                        337
                                                    );
                                                    expect_eq!(
                                                        pop.value_output_count.p(),
                                                        Ptr::to(&mut op1.value_output_count()),
                                                        i32,
                                                        i32,
                                                        c"pop.value_output_count",
                                                        c"op1->ValueOutputCount()",
                                                        c"../../test/unittests/compiler/machine-operator-unittest.cc",
                                                        338
                                                    );
                                                    rt::local!(
                                                        machine3 = MachineOperatorBuilder::construct(
                                                            self.zone(),
                                                            self.word_rep(),
                                                            MachineOperatorBuilder::NO_FLAGS,
                                                            AlignmentRequirements::full_unaligned_access_support()
                                                        )
                                                    );
                                                    expect_true!(
                                                        pop.constructor.get::<unsafe fn(
                                                            *mut MachineOperatorBuilder,
                                                        )
                                                            -> OptionalOperator, _>(
                                                            machine1
                                                        )(
                                                            pop.constructor.adjust(machine1).raw()
                                                        )
                                                        .is_supported(),
                                                        c"../../test/unittests/compiler/machine-operator-unittest.cc",
                                                        c"(machine1.*pop.constructor)().IsSupported()",
                                                        341
                                                    );
                                                    expect_false_2!(
                                                        pop.constructor.get::<unsafe fn(
                                                            *mut MachineOperatorBuilder,
                                                        )
                                                            -> OptionalOperator, _>(
                                                            machine3
                                                        )(
                                                            pop.constructor.adjust(machine3).raw()
                                                        )
                                                        .is_supported(),
                                                        c"../../test/unittests/compiler/machine-operator-unittest.cc",
                                                        c"(machine3.*pop.constructor)().IsSupported()",
                                                        342
                                                    );
                                                }
                                                machine_rep2_done = true;
                                            }
                                        }
                                    }
                                }
                                machine_rep1_done = true;
                            }
                        }
                    }
                    pop_done = true;
                }
            }
        }
    }
}

pub static MACHINE_OPTIONAL_OPERATOR_TEST_OPTIONAL_OPERATORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optional_operator_test_optional_operators_test_test_info() {
    *MACHINE_OPTIONAL_OPERATOR_TEST_OPTIONAL_OPERATORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptionalOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptionalOperators".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 325)).0), get_type_id_machine_optional_operator_test(), SuiteApiResolver::<MachineOptionalOperatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 325), SuiteApiResolver::<MachineOptionalOperatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 325), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptionalOperatorTestOptionalOperatorsTest>(TestFactoryImpl::<MachineOptionalOperatorTestOptionalOperatorsTest>::new_machine_optional_operator_test_optional_operators_test())).0).release().cast())
    };
}

impl MachineOptionalOperatorTestOptionalOperatorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MachineOptionalOperatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIONAL_OPERATOR_TEST_OPTIONAL_OPERATORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MachineOptionalOperatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MachineOptionalOperatorTestOptionalOperatorsTestVtable {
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
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest {
    pub base: TestWithZone,
}

rt::derives!(MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest, base: TestWithZone);

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                MachineRepresentation::Word32,
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32And()".p(), c"machine.WordAnd()".p(), Ptr::to(&mut machine.word32_and()), Ptr::to(&mut machine.word_and())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        356,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32Or()".p(), c"machine.WordOr()".p(), Ptr::to(&mut machine.word32_or()), Ptr::to(&mut machine.word_or())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        357,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32Xor()".p(), c"machine.WordXor()".p(), Ptr::to(&mut machine.word32_xor()), Ptr::to(&mut machine.word_xor())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        358,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32Shl()".p(), c"machine.WordShl()".p(), Ptr::to(&mut machine.word32_shl()), Ptr::to(&mut machine.word_shl())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        359,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32Shr()".p(), c"machine.WordShr()".p(), Ptr::to(&mut machine.word32_shr()), Ptr::to(&mut machine.word_shr())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        360,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32Sar()".p(), c"machine.WordSar()".p(), Ptr::to(&mut machine.word32_sar()), Ptr::to(&mut machine.word_sar(ShiftKind::Normal))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        361,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32Ror()".p(), c"machine.WordRor()".p(), Ptr::to(&mut machine.word32_ror()), Ptr::to(&mut machine.word_ror())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        362,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word32Equal()".p(), c"machine.WordEqual()".p(), Ptr::to(&mut machine.word32_equal()), Ptr::to(&mut machine.word_equal())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        363,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int32Add()".p(), c"machine.IntAdd()".p(), Ptr::to(&mut machine.int32_add()), Ptr::to(&mut machine.int_add())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        364,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int32Sub()".p(), c"machine.IntSub()".p(), Ptr::to(&mut machine.int32_sub()), Ptr::to(&mut machine.int_sub())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        365,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int32Mul()".p(), c"machine.IntMul()".p(), Ptr::to(&mut machine.int32_mul()), Ptr::to(&mut machine.int_mul())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        366,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int32Div()".p(), c"machine.IntDiv()".p(), Ptr::to(&mut machine.int32_div()), Ptr::to(&mut machine.int_div())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        367,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Uint32Div()".p(), c"machine.UintDiv()".p(), Ptr::to(&mut machine.uint32_div()), Ptr::to(&mut machine.uint_div())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        368,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int32Mod()".p(), c"machine.IntMod()".p(), Ptr::to(&mut machine.int32_mod()), Ptr::to(&mut machine.int_mod())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        369,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Uint32Mod()".p(), c"machine.UintMod()".p(), Ptr::to(&mut machine.uint32_mod()), Ptr::to(&mut machine.uint_mod())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        370,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int32LessThan()".p(), c"machine.IntLessThan()".p(), Ptr::to(&mut machine.int32_less_than()), Ptr::to(&mut machine.int_less_than())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        371,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int32LessThanOrEqual()".p(), c"machine.IntLessThanOrEqual()".p(), Ptr::to(&mut machine.int32_less_than_or_equal()), Ptr::to(&mut machine.int_less_than_or_equal())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                    372,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS32_BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_machine_operator_test_pseudo_operators_when_word_size_is32_bit_test_test_info() {
    *MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS32_BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"PseudoOperatorsWhenWordSizeIs32Bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 354)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 354), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 354), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest>(TestFactoryImpl::<MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest>::new_machine_operator_test_pseudo_operators_when_word_size_is32_bit_test())).0).release().cast())
    };
}

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS32_BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: MachineOperatorTestPseudoOperatorsWhenWordSizeIs32BitTestVtable {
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
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest {
    pub base: TestWithZone,
}

rt::derives!(MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest, base: TestWithZone);

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                MachineRepresentation::Word64,
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64And()".p(), c"machine.WordAnd()".p(), Ptr::to(&mut machine.word64_and()), Ptr::to(&mut machine.word_and())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        378,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64Or()".p(), c"machine.WordOr()".p(), Ptr::to(&mut machine.word64_or()), Ptr::to(&mut machine.word_or())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        379,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64Xor()".p(), c"machine.WordXor()".p(), Ptr::to(&mut machine.word64_xor()), Ptr::to(&mut machine.word_xor())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        380,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64Shl()".p(), c"machine.WordShl()".p(), Ptr::to(&mut machine.word64_shl()), Ptr::to(&mut machine.word_shl())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        381,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64Shr()".p(), c"machine.WordShr()".p(), Ptr::to(&mut machine.word64_shr()), Ptr::to(&mut machine.word_shr())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        382,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64Sar()".p(), c"machine.WordSar()".p(), Ptr::to(&mut machine.word64_sar()), Ptr::to(&mut machine.word_sar(ShiftKind::Normal))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        383,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64Ror()".p(), c"machine.WordRor()".p(), Ptr::to(&mut machine.word64_ror()), Ptr::to(&mut machine.word_ror())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        384,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Word64Equal()".p(), c"machine.WordEqual()".p(), Ptr::to(&mut machine.word64_equal()), Ptr::to(&mut machine.word_equal())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        385,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int64Add()".p(), c"machine.IntAdd()".p(), Ptr::to(&mut machine.int64_add()), Ptr::to(&mut machine.int_add())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        386,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int64Sub()".p(), c"machine.IntSub()".p(), Ptr::to(&mut machine.int64_sub()), Ptr::to(&mut machine.int_sub())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        387,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int64Mul()".p(), c"machine.IntMul()".p(), Ptr::to(&mut machine.int64_mul()), Ptr::to(&mut machine.int_mul())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        388,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int64Div()".p(), c"machine.IntDiv()".p(), Ptr::to(&mut machine.int64_div()), Ptr::to(&mut machine.int_div())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        389,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Uint64Div()".p(), c"machine.UintDiv()".p(), Ptr::to(&mut machine.uint64_div()), Ptr::to(&mut machine.uint_div())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        390,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int64Mod()".p(), c"machine.IntMod()".p(), Ptr::to(&mut machine.int64_mod()), Ptr::to(&mut machine.int_mod())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        391,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Uint64Mod()".p(), c"machine.UintMod()".p(), Ptr::to(&mut machine.uint64_mod()), Ptr::to(&mut machine.uint_mod())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        392,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int64LessThan()".p(), c"machine.IntLessThan()".p(), Ptr::to(&mut machine.int64_less_than()), Ptr::to(&mut machine.int_less_than())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                        393,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"machine.Int64LessThanOrEqual()".p(), c"machine.IntLessThanOrEqual()".p(), Ptr::to(&mut machine.int64_less_than_or_equal()), Ptr::to(&mut machine.int_less_than_or_equal())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/machine-operator-unittest.cc".p(),
                    394,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS64_BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_machine_operator_test_pseudo_operators_when_word_size_is64_bit_test_test_info() {
    *MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS64_BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOperatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"PseudoOperatorsWhenWordSizeIs64Bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 376)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 376), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/machine-operator-unittest.cc".p(), 376), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest>(TestFactoryImpl::<MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest>::new_machine_operator_test_pseudo_operators_when_word_size_is64_bit_test())).0).release().cast())
    };
}

impl MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPERATOR_TEST_PSEUDO_OPERATORS_WHEN_WORD_SIZE_IS64_BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: MachineOperatorTestPseudoOperatorsWhenWordSizeIs64BitTestVtable {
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
},));
