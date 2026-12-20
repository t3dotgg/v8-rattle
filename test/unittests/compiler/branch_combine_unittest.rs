// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/branch-combine-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0474_80474, __Cr_unique_ptr_4804_64804, __Cr_unique_ptr_4ea3_94ea3, __Cr_unique_ptr_e51c_ae51c,
    __Cr_unique_ptr_e7d7_0e7d7, __Cr_unique_ptr_e8d8_9e8d8, make_unique_T_712, unique_ptr_133b, unique_ptr_1734,
    unique_ptr_17b1, unique_ptr_202b, unique_ptr_231b, unique_ptr_29e7, unique_ptr_2a5b, unique_ptr_3b05,
    unique_ptr_44ec, unique_ptr_4dca, unique_ptr_4ddf, unique_ptr_4e5e, unique_ptr_5b13, unique_ptr_6022,
    unique_ptr_61ef, unique_ptr_6b62, unique_ptr_72ce, unique_ptr_76c0, unique_ptr_a9c4, unique_ptr_c2bf,
    unique_ptr_c48e, unique_ptr_c8a7, unique_ptr_d0df, unique_ptr_de9c, unique_ptr_ed02, unique_ptr_f233,
    unique_ptr_f3ee, unique_ptr_fab7, unique_ptr_fae7,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel};
use crate::src::copies::base::overflowing_math::AddWithWraparound_i32;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{
    BinopGen_i32, CompareWrapper, Int32BinopInputShapeTester, RawMachineAssemblerTester_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static int32cmp_opcodes: rt::Global<[IrOpcode_Value; 5]> = rt::Global::new([
    IrOpcode::kWord32Equal,
    IrOpcode::kInt32LessThan,
    IrOpcode::kInt32LessThanOrEqual,
    IrOpcode::kUint32LessThan,
    IrOpcode::kUint32LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualZero_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualZero_1_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineWord32EqualZero_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineWord32EqualZero_1_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineWord32EqualZero_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineWord32EqualZero_1_Test_vtable {
        destroy: BranchCombineTest_BranchCombineWord32EqualZero_1_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineWord32EqualZero_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineWord32EqualZero_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineWord32EqualZero_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineWord32EqualZero_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with x == 0
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let eq_constant: i32 = -1033;
        let ne_constant: i32 = 825118;
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Word32Equal(
                &raw mut (*m).base_RawMachineAssembler,
                p0,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a == 0 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }
}

pub static BranchCombineTest_BranchCombineWord32EqualZero_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineWord32EqualZero_1_Test_test_info_() {
    *BranchCombineTest_BranchCombineWord32EqualZero_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_44ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32EqualZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_44ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineWord32EqualZero_1_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineWord32EqualZero_1_Test>::internal_new_26618(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineWord32EqualZero_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualZero_chain_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineWord32EqualZero_chain_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_vtable {
        destroy: BranchCombineTest_BranchCombineWord32EqualZero_chain_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineWord32EqualZero_chain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineWord32EqualZero_chain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineWord32EqualZero_chain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with a chain of x == 0 == 0 == 0 ...
        let eq_constant: i32 = -1133;
        let ne_constant: i32 = 815118;
        for k in 0..6i32 {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor_MachineType(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int32(),
            );
            let _m = rt::guard(m);
            let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
            let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
            let _blocka = rt::guard(&raw mut blocka);
            let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
            let _blockb = rt::guard(&raw mut blockb);
            let mut cond = p0;
            for _ in 0..k {
                cond = RawMachineAssembler::Word32Equal(
                    &raw mut (*m).base_RawMachineAssembler,
                    cond,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
                );
            }
            RawMachineAssembler::Branch(
                &raw mut (*m).base_RawMachineAssembler,
                cond,
                &raw mut blocka,
                &raw mut blockb,
                branch_hint::kNone,
            );
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
            );
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
            );
            let range_1 = ValueHelper::int32_vector();
            for a in rt::values(range_1.begin(), range_1.end()) {
                let expect: i32 = if (k & 1) == 1 {
                    if a == 0 { eq_constant } else { ne_constant }
                } else if a == 0 {
                    ne_constant
                } else {
                    eq_constant
                };
                let _cmp =
                    base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_test_info_() {
    *BranchCombineTest_BranchCombineWord32EqualZero_chain_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4dca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32EqualZero_chain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_4dca::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineWord32EqualZero_chain_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineWord32EqualZero_chain_Test,
                >::internal_new_9c02d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineWord32EqualZero_chain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32LessThanZero_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32LessThanZero_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32LessThanZero_1_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32LessThanZero_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32LessThanZero_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32LessThanZero_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with x < 0
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let eq_constant: i32 = -1433;
        let ne_constant: i32 = 845118;
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32LessThan(
                &raw mut (*m).base_RawMachineAssembler,
                p0,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a < 0 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32LessThanZero_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_202b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32LessThanZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_202b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineInt32LessThanZero_1_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineInt32LessThanZero_1_Test>::internal_new_a219a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32LessThanZero_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32LessThan100_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32LessThan100_1_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32LessThan100_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32LessThan100_1_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32LessThan100_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32LessThan100_1_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32LessThan100_1_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32LessThan100_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32LessThan100_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32LessThan100_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32LessThan100_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with x < 100
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let eq_constant: i32 = 1471;
        let ne_constant: i32 = 88845718;
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Uint32LessThan(
                &raw mut (*m).base_RawMachineAssembler,
                p0,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 100),
            ),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a < 100 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expect,
                CallHelper::<i32>::compiler_Call_u32_u32_27_8ccd1(m as *mut CallHelper<i32>, a),
            );
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32LessThan100_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32LessThan100_1_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32LessThan100_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d0df);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32LessThan100_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_d0df::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineUint32LessThan100_1_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineUint32LessThan100_1_Test>::internal_new_bbe8a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32LessThan100_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with x <= 100
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let eq_constant: i32 = 1479;
        let ne_constant: i32 = 77845719;
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Uint32LessThanOrEqual(
                &raw mut (*m).base_RawMachineAssembler,
                p0,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 100),
            ),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a <= 100 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expect,
                CallHelper::<i32>::compiler_Call_u32_u32_27_8ccd1(m as *mut CallHelper<i32>, a),
            );
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e7d7_0e7d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32LessThanOrEqual100_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                114,
            ),
            __Cr_unique_ptr_e7d7_0e7d7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test,
                >::internal_new_9b14f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_vtable {
        destroy: BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with 0 < x
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let eq_constant: i32 = -2033;
        let ne_constant: i32 = 225118;
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32LessThan(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
                p0,
            ),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if 0 < a { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }
}

pub static BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_test_info_() {
    *BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2bf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineZeroLessThanInt32_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_c2bf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test>::internal_new_1cf14(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineZeroLessThanInt32_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with x > 0
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let eq_constant: i32 = -1073;
        let ne_constant: i32 = 825178;
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32GreaterThan(
                &raw mut (*m).base_RawMachineAssembler,
                p0,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a > 0 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a9c4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32GreaterThanZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_a9c4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test,
                >::internal_new_0a4e2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualP_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualP_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualP_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualP_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualP_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualP_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualP_Test),
    pub Setup:
        unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualP_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineWord32EqualP_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineWord32EqualP_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineWord32EqualP_Test_vtable {
        destroy: BranchCombineTest_BranchCombineWord32EqualP_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineWord32EqualP_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineWord32EqualP_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineWord32EqualP_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineWord32EqualP_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test combining a branch with an Word32Equal.
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let eq_constant: i32 = -1035;
        let ne_constant: i32 = 825018;
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Word32Equal(&raw mut (*m).base_RawMachineAssembler, p0, p1),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if a == b { eq_constant } else { ne_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineWord32EqualP_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineWord32EqualP_Test_test_info_() {
    *BranchCombineTest_BranchCombineWord32EqualP_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32EqualP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_6b62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineWord32EqualP_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineWord32EqualP_Test>::internal_new_eba36(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineWord32EqualP_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualI_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32EqualI_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualI_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualI_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualI_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualI_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualI_Test),
    pub Setup:
        unsafe fn(*mut BranchCombineTest_BranchCombineWord32EqualI_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineWord32EqualI_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineWord32EqualI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineWord32EqualI_Test_vtable {
        destroy: BranchCombineTest_BranchCombineWord32EqualI_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineWord32EqualI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineWord32EqualI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineWord32EqualI_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineWord32EqualI_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let eq_constant: i32 = -1135;
        let ne_constant: i32 = 925718;
        for left in 0..2i32 {
            let range_1 = ValueHelper::int32_vector();
            for a in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor_MachineType(
                    m,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                    MachineType::Int32(),
                );
                let _m = rt::guard(m);
                let p0 = RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, a);
                let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
                let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
                let _blocka = rt::guard(&raw mut blocka);
                let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
                let _blockb = rt::guard(&raw mut blockb);
                if left == 1 {
                    RawMachineAssembler::Branch(
                        &raw mut (*m).base_RawMachineAssembler,
                        RawMachineAssembler::Word32Equal(&raw mut (*m).base_RawMachineAssembler, p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        branch_hint::kNone,
                    );
                }
                if left == 0 {
                    RawMachineAssembler::Branch(
                        &raw mut (*m).base_RawMachineAssembler,
                        RawMachineAssembler::Word32Equal(&raw mut (*m).base_RawMachineAssembler, p1, p0),
                        &raw mut blocka,
                        &raw mut blockb,
                        branch_hint::kNone,
                    );
                }
                RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
                );
                RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
                );
                let range_2 = ValueHelper::int32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let expect: i32 = if a == b { eq_constant } else { ne_constant };
                    let _cmp =
                        base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, b));
                    rt::check!(_cmp, V8_Fatal, c"expect == m.Call(b)");
                }
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineWord32EqualI_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineWord32EqualI_Test_test_info_() {
    *BranchCombineTest_BranchCombineWord32EqualI_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed02);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32EqualI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_ed02::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineWord32EqualI_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineWord32EqualI_Test>::internal_new_7d9ee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineWord32EqualI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpP_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpP_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpP_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpP_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpP_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpP_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpP_Test),
    pub Setup: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpP_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpP_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpP_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpP_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpP_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpP_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpP_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpP_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpP_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let eq_constant: i32 = -1235;
        let ne_constant: i32 = 725018;
        for op in 0..2i32 {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int32(),
                MachineType::Int32(),
            );
            let _m = rt::guard(m);
            let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
            let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
            let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
            let _blocka = rt::guard(&raw mut blocka);
            let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
            let _blockb = rt::guard(&raw mut blockb);
            if op == 0 {
                RawMachineAssembler::Branch(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32LessThan(&raw mut (*m).base_RawMachineAssembler, p0, p1),
                    &raw mut blocka,
                    &raw mut blockb,
                    branch_hint::kNone,
                );
            }
            if op == 1 {
                RawMachineAssembler::Branch(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32LessThanOrEqual(&raw mut (*m).base_RawMachineAssembler, p0, p1),
                    &raw mut blocka,
                    &raw mut blockb,
                    branch_hint::kNone,
                );
            }
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
            );
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
            );
            let range_1 = ValueHelper::int32_vector();
            for a in rt::values(range_1.begin(), range_1.end()) {
                let range_2 = ValueHelper::int32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let mut expect: i32 = 0;
                    if op == 0 {
                        expect = if a < b { eq_constant } else { ne_constant };
                    }
                    if op == 1 {
                        expect = if a <= b { eq_constant } else { ne_constant };
                    }
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(
                        expect,
                        CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
                }
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpP_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpP_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpP_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_231b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_231b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpP_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineInt32CmpP_Test>::internal_new_828df(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpP_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpI_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpI_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpI_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpI_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpI_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpI_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpI_Test),
    pub Setup: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpI_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpI_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpI_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpI_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpI_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpI_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let eq_constant: i32 = -1175;
        let ne_constant: i32 = 927711;
        for op in 0..2i32 {
            let range_1 = ValueHelper::int32_vector();
            for a in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor_MachineType(
                    m,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                    MachineType::Int32(),
                );
                let _m = rt::guard(m);
                let p0 = RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, a);
                let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
                let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
                let _blocka = rt::guard(&raw mut blocka);
                let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
                let _blockb = rt::guard(&raw mut blockb);
                if op == 0 {
                    RawMachineAssembler::Branch(
                        &raw mut (*m).base_RawMachineAssembler,
                        RawMachineAssembler::Int32LessThan(&raw mut (*m).base_RawMachineAssembler, p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        branch_hint::kNone,
                    );
                }
                if op == 1 {
                    RawMachineAssembler::Branch(
                        &raw mut (*m).base_RawMachineAssembler,
                        RawMachineAssembler::Int32LessThanOrEqual(&raw mut (*m).base_RawMachineAssembler, p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        branch_hint::kNone,
                    );
                }
                RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
                );
                RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
                );
                let range_2 = ValueHelper::int32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let mut expect: i32 = 0;
                    if op == 0 {
                        expect = if a < b { eq_constant } else { ne_constant };
                    }
                    if op == 1 {
                        expect = if a <= b { eq_constant } else { ne_constant };
                    }
                    let _cmp =
                        base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, b));
                    rt::check!(_cmp, V8_Fatal, c"expect == m.Call(b)");
                }
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpI_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpI_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpI_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c48e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_c48e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpI_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineInt32CmpI_Test>::internal_new_1c795(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

// Now come the sophisticated tests for many input shape combinations.

/// Materializes a boolean (1 or 0) from a comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpMaterializeBoolGen {
    pub base: BinopGen_i32,
    pub w: CompareWrapper,
    pub invert: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpMaterializeBoolGen_vtable {
    pub gen_: unsafe fn(*mut CmpMaterializeBoolGen, *mut RawMachineAssemblerTester_i32, *mut Node, *mut Node),
    pub expected: unsafe fn(*mut CmpMaterializeBoolGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpMaterializeBoolGen),
    pub delete: unsafe fn(*mut CmpMaterializeBoolGen),
}

pub static CmpMaterializeBoolGen_VTABLE: rt::Const<(rt::VTable<CmpMaterializeBoolGen_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CmpMaterializeBoolGen_vtable {
            gen_: CmpMaterializeBoolGen::gen_,
            expected: CmpMaterializeBoolGen::expected,
            destroy: CmpMaterializeBoolGen::dtor,
            delete: |p0| unsafe {
                CmpMaterializeBoolGen::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl CmpMaterializeBoolGen {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BinopGen_i32::dtor(this as *mut BinopGen_i32); }

    #[inline]
    pub unsafe fn new(opcode: IrOpcode_Value, i: bool) -> Self {
        let mut this = Self { base: BinopGen_i32::new(), w: CompareWrapper::new(opcode), invert: i };
        this.base.vptr = &raw const CmpMaterializeBoolGen_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester_i32, a: *mut Node, b: *mut Node) {
        let mut cond = (*this).w.MakeNode(m, a, b);
        if (*this).invert {
            cond = RawMachineAssembler::Word32Equal(
                &raw mut (*m).base_RawMachineAssembler,
                cond,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            );
        }
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, cond);
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, a: i32, b: i32) -> i32 {
        if (*this).invert {
            return if !(*this).w.Int32Compare(a, b) { 1 } else { 0 };
        }
        if (*this).w.Int32Compare(a, b) { 1 } else { 0 }
    }
}

/// Generates a branch and return one of two values from a comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpBranchGen {
    pub base: BinopGen_i32,
    pub w: CompareWrapper,
    pub invert: bool,
    pub true_first: bool,
    pub eq_constant: i32,
    pub ne_constant: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpBranchGen_vtable {
    pub gen_: unsafe fn(*mut CmpBranchGen, *mut RawMachineAssemblerTester_i32, *mut Node, *mut Node),
    pub expected: unsafe fn(*mut CmpBranchGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpBranchGen),
    pub delete: unsafe fn(*mut CmpBranchGen),
}

pub static CmpBranchGen_VTABLE: rt::Const<(rt::VTable<CmpBranchGen_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CmpBranchGen_vtable {
        gen_: CmpBranchGen::gen_,
        expected: CmpBranchGen::expected,
        destroy: CmpBranchGen::dtor,
        delete: |p0| unsafe {
            CmpBranchGen::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CmpBranchGen {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BinopGen_i32::dtor(this as *mut BinopGen_i32); }

    #[inline]
    pub unsafe fn new(opcode: IrOpcode_Value, i: bool, t: bool, eq: i32, ne: i32) -> Self {
        let mut this = Self {
            base: BinopGen_i32::new(),
            w: CompareWrapper::new(opcode),
            invert: i,
            true_first: t,
            eq_constant: eq,
            ne_constant: ne,
        };
        this.base.vptr = &raw const CmpBranchGen_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester_i32, a: *mut Node, b: *mut Node) {
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        let mut cond = (*this).w.MakeNode(m, a, b);
        if (*this).invert {
            cond = RawMachineAssembler::Word32Equal(
                &raw mut (*m).base_RawMachineAssembler,
                cond,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            );
        }
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            cond,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        if (*this).true_first {
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, (*this).eq_constant),
            );
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, (*this).ne_constant),
            );
        } else {
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, (*this).ne_constant),
            );
            RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, (*this).eq_constant),
            );
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, a: i32, b: i32) -> i32 {
        if (*this).invert {
            return if !(*this).w.Int32Compare(a, b) { (*this).eq_constant } else { (*this).ne_constant };
        }
        if (*this).w.Int32Compare(a, b) { (*this).eq_constant } else { (*this).ne_constant }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(int32cmp_opcodes.p()) {
            let mut gen_ = CmpMaterializeBoolGen::new(*(int32cmp_opcodes.p() as *mut IrOpcode_Value).add(i), false);
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                &raw mut gen_ as *mut BinopGen_i32,
            );
            Int32BinopInputShapeTester::TestAllInputShapes(&raw mut tester);
            i = i.wrapping_add(1);
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17b1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpAllInputShapes_materialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    344,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                344,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                344,
            ),
            unique_ptr_17b1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test,
                >::internal_new_cb548());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(int32cmp_opcodes.p()) {
            let mut gen_ = CmpMaterializeBoolGen::new(*(int32cmp_opcodes.p() as *mut IrOpcode_Value).add(i), true);
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                &raw mut gen_ as *mut BinopGen_i32,
            );
            Int32BinopInputShapeTester::TestAllInputShapes(&raw mut tester);
            i = i.wrapping_add(1);
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4ea3_94ea3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpAllInputShapes_inverted_materialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                353,
            ),
            __Cr_unique_ptr_4ea3_94ea3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test,
                >::internal_new_d36dc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut IrOpcode_Value).offset(i as isize),
                false,
                false,
                995i32.wrapping_add(i),
                (-1011i32).wrapping_sub(i),
            );
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                &raw mut gen_ as *mut BinopGen_i32,
            );
            Int32BinopInputShapeTester::TestAllInputShapes(&raw mut tester);
            i = i.wrapping_add(1);
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1734);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpAllInputShapes_branch_true".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                361,
            ),
            unique_ptr_1734::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test,
                >::internal_new_eb509());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut IrOpcode_Value).offset(i as isize),
                false,
                true,
                795i32.wrapping_add(i),
                (-2011i32).wrapping_sub(i),
            );
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                &raw mut gen_ as *mut BinopGen_i32,
            );
            Int32BinopInputShapeTester::TestAllInputShapes(&raw mut tester);
            i = i.wrapping_add(1);
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0474_80474);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpAllInputShapes_branch_false".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                369,
            ),
            __Cr_unique_ptr_0474_80474::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test,
                >::internal_new_d6d8d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut IrOpcode_Value).offset(i as isize),
                true,
                false,
                695i32.wrapping_add(i),
                (-3011i32).wrapping_sub(i),
            );
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                &raw mut gen_ as *mut BinopGen_i32,
            );
            Int32BinopInputShapeTester::TestAllInputShapes(&raw mut tester);
            i = i.wrapping_add(1);
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76c0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpAllInputShapes_inverse_branch_true".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_76c0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test,
                >::internal_new_6a8e8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut IrOpcode_Value).offset(i as isize),
                true,
                true,
                595i32.wrapping_add(i),
                (-4011i32).wrapping_sub(i),
            );
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                &raw mut gen_ as *mut BinopGen_i32,
            );
            Int32BinopInputShapeTester::TestAllInputShapes(&raw mut tester);
            i = i.wrapping_add(1);
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32CmpAllInputShapes_inverse_branch_false".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                387,
            ),
            unique_ptr_29e7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test,
                >::internal_new_7c15e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineFloat64Compares_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineFloat64Compares_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineFloat64Compares_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineFloat64Compares_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineFloat64Compares_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineFloat64Compares_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineFloat64Compares_Test),
    pub Setup:
        unsafe fn(*mut BranchCombineTest_BranchCombineFloat64Compares_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineFloat64Compares_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineFloat64Compares_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineFloat64Compares_Test_vtable {
        destroy: BranchCombineTest_BranchCombineFloat64Compares_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineFloat64Compares_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineFloat64Compares_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineFloat64Compares_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineFloat64Compares_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inf: f64 = f64::INFINITY;
        let nan: f64 = f64::NAN;
        let mut inputs: [f64; 6] = [0.0, 1.0, -1.0, -inf, inf, nan];
        let eq_constant: i32 = -1733;
        let ne_constant: i32 = 915118;
        let mut input_a: f64 = 0.0;
        let mut input_b: f64 = 0.0;
        let mut cmps: [CompareWrapper; 3] = [
            CompareWrapper::new(IrOpcode::kFloat64Equal),
            CompareWrapper::new(IrOpcode::kFloat64LessThan),
            CompareWrapper::new(IrOpcode::kFloat64LessThanOrEqual),
        ];
        let mut c: usize = 0;
        while c < rt::len(&raw const cmps) {
            let cmp = *(&raw mut cmps as *mut CompareWrapper).add(c);
            for invert in 0..2i32 {
                rt::local!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                );
                let _m = rt::guard(m);
                let a = RawMachineAssembler::LoadFromPointer(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut input_a as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let b = RawMachineAssembler::LoadFromPointer(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut input_b as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
                let _blocka = rt::guard(&raw mut blocka);
                let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
                let _blockb = rt::guard(&raw mut blockb);
                let mut cond = cmp.MakeNode(m, a, b);
                if invert != 0 {
                    cond = RawMachineAssembler::Word32Equal(
                        &raw mut (*m).base_RawMachineAssembler,
                        cond,
                        RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
                    );
                }
                RawMachineAssembler::Branch(
                    &raw mut (*m).base_RawMachineAssembler,
                    cond,
                    &raw mut blocka,
                    &raw mut blockb,
                    branch_hint::kNone,
                );
                RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, eq_constant),
                );
                RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, ne_constant),
                );
                let mut i: usize = 0;
                while i < rt::len(&raw const inputs) {
                    let mut j: usize = 0;
                    while j < rt::len(&raw const inputs) {
                        input_a = *(&raw mut inputs as *mut f64).add(i);
                        input_b = *(&raw mut inputs as *mut f64).add(j);
                        let expected: i32 = if invert != 0 {
                            if cmp.Float64Compare(input_a, input_b) { ne_constant } else { eq_constant }
                        } else if cmp.Float64Compare(input_a, input_b) {
                            eq_constant
                        } else {
                            ne_constant
                        };
                        let _cmp = base_CmpEQImpl_T_T_424_52daf(
                            expected,
                            CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>),
                        );
                        rt::check!(_cmp, V8_Fatal, c"expected == m.Call()");
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
            }
            c = c.wrapping_add(1);
        }
    }
}

pub static BranchCombineTest_BranchCombineFloat64Compares_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineFloat64Compares_Test_test_info_() {
    *BranchCombineTest_BranchCombineFloat64Compares_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e5e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineFloat64Compares".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    395,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                395,
            ),
            unique_ptr_4e5e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineFloat64Compares_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineFloat64Compares_Test>::internal_new_ef57f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineFloat64Compares_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineEffectLevel_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineEffectLevel_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineEffectLevel_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineEffectLevel_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineEffectLevel_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineEffectLevel_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineEffectLevel_Test),
    pub Setup:
        unsafe fn(*mut BranchCombineTest_BranchCombineEffectLevel_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineEffectLevel_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineEffectLevel_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineEffectLevel_Test_vtable {
        destroy: BranchCombineTest_BranchCombineEffectLevel_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineEffectLevel_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineEffectLevel_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineEffectLevel_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineEffectLevel_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that the load doesn't get folded into the branch, as there's a store
        // between them. See http://crbug.com/611976.
        let mut input: i32 = 0;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let a = RawMachineAssembler::LoadFromPointer(
            &raw mut (*m).base_RawMachineAssembler,
            &raw mut input as *mut rt::c_void,
            MachineType::Int32(),
            0,
        );
        let compare = RawMachineAssembler::Word32And(
            &raw mut (*m).base_RawMachineAssembler,
            a,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 1),
        );
        let equal = RawMachineAssembler::Word32Equal(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        RawMachineAssembler::StoreToPointer(
            &raw mut (*m).base_RawMachineAssembler,
            &raw mut input as *mut rt::c_void,
            machine_representation::kWord32,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 1),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            equal,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 42),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(42, CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>));
        rt::check!(_cmp, V8_Fatal, c"42 == m.Call()");
    }
}

pub static BranchCombineTest_BranchCombineEffectLevel_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineEffectLevel_Test_test_info_() {
    *BranchCombineTest_BranchCombineEffectLevel_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e8d8_9e8d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineEffectLevel".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                442,
            ),
            __Cr_unique_ptr_e8d8_9e8d8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineEffectLevel_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineEffectLevel_Test>::internal_new_e4c37(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineEffectLevel_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32AddLessThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddLessThanZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddLessThanZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddLessThanZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddLessThanZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddLessThanZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32AddLessThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32AddLessThanZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32AddLessThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32AddLessThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32AddLessThanZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32LessThan(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if AddWithWraparound_i32(a, b) < 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32AddLessThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4804_64804);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32AddLessThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                463,
            ),
            __Cr_unique_ptr_4804_64804::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BranchCombineTest_BranchCombineInt32AddLessThanZero_Test>>(
                    TestFactoryImpl::<BranchCombineTest_BranchCombineInt32AddLessThanZero_Test>::internal_new_a3a78(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32AddLessThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32GreaterThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if AddWithWraparound_i32(a, b) >= 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b13);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32AddGreaterThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_5b13::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test,
                >::internal_new_b2b9c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32AddGreaterThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32GreaterThan(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 > AddWithWraparound_i32(a, b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32ZeroGreaterThanAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    517,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                517,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                517,
            ),
            unique_ptr_c8a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test,
                >::internal_new_0880f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32LessThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 <= AddWithWraparound_i32(a, b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_72ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32ZeroLessThanOrEqualAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                544,
            ),
            unique_ptr_72ce::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test,
                >::internal_new_ff1b5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32LessThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if a.wrapping_add(b) <= 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_133b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32AddLessThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    571,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                571,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                571,
            ),
            unique_ptr_133b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test,
                >::internal_new_e277f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32AddLessThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32GreaterThan(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if a.wrapping_add(b) > 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f3ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32AddGreaterThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    597,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                597,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                597,
            ),
            unique_ptr_f3ee::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test,
                >::internal_new_a4156());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32AddGreaterThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32GreaterThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 >= a.wrapping_add(b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fae7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32ZeroGreaterThanOrEqualAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    623,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                623,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                623,
            ),
            unique_ptr_fae7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test,
                >::internal_new_c6b73());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Int32Add(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32LessThan(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 < a.wrapping_add(b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ddf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32ZeroLessThanAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    649,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                649,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                649,
            ),
            unique_ptr_4ddf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test,
                >::internal_new_35350());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32AndLessThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndLessThanZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndLessThanZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndLessThanZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndLessThanZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndLessThanZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineWord32AndLessThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineWord32AndLessThanZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineWord32AndLessThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineWord32AndLessThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineWord32AndLessThanZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32LessThan(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) < 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineWord32AndLessThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de9c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32AndLessThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    675,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                675,
            ),
            unique_ptr_de9c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineWord32AndLessThanZero_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineWord32AndLessThanZero_Test,
                >::internal_new_18a5f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineWord32AndLessThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32GreaterThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) >= 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e51c_ae51c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32AndGreaterThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    701,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                701,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                701,
            ),
            __Cr_unique_ptr_e51c_ae51c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test,
                >::internal_new_4c944());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineWord32AndGreaterThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32GreaterThan(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 > (a & b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6022);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32ZeroGreaterThanAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    727,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                727,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                727,
            ),
            unique_ptr_6022::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test,
                >::internal_new_fde8b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Int32LessThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 <= (a & b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_test_info_() {
    *BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fab7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineInt32ZeroLessThanOrEqualAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    753,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                753,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                753,
            ),
            unique_ptr_fab7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test,
                >::internal_new_08d05());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32LessThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) <= 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3b05);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32AndLessThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    779,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                779,
            ),
            unique_ptr_3b05::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test,
                >::internal_new_082a1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32GreaterThan(
            &raw mut (*m).base_RawMachineAssembler,
            add,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) > 0 { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_61ef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32AndGreaterThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    805,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                805,
            ),
            unique_ptr_61ef::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test,
                >::internal_new_65337());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32GreaterThanOrEqual(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 >= (a & b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a5b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32ZeroGreaterThanOrEqualAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    831,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                831,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                831,
            ),
            unique_ptr_2a5b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test,
                >::internal_new_d53ba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_vtable {
    pub destroy: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub delete: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub SetUp: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub TearDown: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub TestBody: unsafe fn(*mut BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub Setup: unsafe fn(
        *mut BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_vtable {
        destroy: BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test::dtor,
        delete: |p0| unsafe {
            BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        let add = RawMachineAssembler::Word32And(&raw mut (*m).base_RawMachineAssembler, p0, p1);
        let compare = RawMachineAssembler::Uint32LessThan(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
            add,
        );
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        RawMachineAssembler::Branch(
            &raw mut (*m).base_RawMachineAssembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, t_constant),
        );
        RawMachineAssembler::Bind(&raw mut (*m).base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, f_constant),
        );
        let range_1 = ValueHelper::uint32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 < (a & b) { t_constant } else { f_constant };
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_u32_u32(m as *mut CallHelper<i32>, a, b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a, b)");
            }
        }
    }
}

pub static BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_test_info_() {
    *BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f233);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUint32ZeroLessThanAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    857,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                857,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                857,
            ),
            unique_ptr_f233::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test>,
                >(TestFactoryImpl::<
                    BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test,
                >::internal_new_ea4b4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
