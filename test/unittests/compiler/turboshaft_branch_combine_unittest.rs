// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-branch-combine-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3415_c3415, __Cr_unique_ptr_56db_956db, __Cr_unique_ptr_85da_485da, __Cr_unique_ptr_9b19_f9b19,
    __Cr_unique_ptr_ced9_cced9, make_unique_T_712, unique_ptr_09e0, unique_ptr_163c, unique_ptr_17d8, unique_ptr_1a62,
    unique_ptr_1c84, unique_ptr_2d12, unique_ptr_2ed9, unique_ptr_3a6b, unique_ptr_47a0, unique_ptr_4995,
    unique_ptr_53d0, unique_ptr_5402, unique_ptr_5964, unique_ptr_61dd, unique_ptr_6370, unique_ptr_6dde,
    unique_ptr_8183, unique_ptr_8411, unique_ptr_87bc, unique_ptr_8808, unique_ptr_9214, unique_ptr_930d,
    unique_ptr_a3cf, unique_ptr_a792, unique_ptr_a9a2, unique_ptr_b5c0, unique_ptr_da80, unique_ptr_dfc1,
    unique_ptr_e07e, unique_ptr_e489,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_379c, ReducerBase};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, OpIndex, V, WordWithBits};
use crate::src::copies::base::overflowing_math::AddWithWraparound_i32;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    BinopGen_i32, CompareWrapper, Int32BinopInputShapeTester, RawMachineAssemblerTester_i32, TurboshaftComparison,
    turboshaft_comparison,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_LoadStoreSimplificationReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static int32cmp_opcodes: rt::Global<[TurboshaftComparison; 5]> = rt::Global::new([
    turboshaft_comparison::kWord32Equal,
    turboshaft_comparison::kInt32LessThan,
    turboshaft_comparison::kInt32LessThanOrEqual,
    turboshaft_comparison::kUint32LessThan,
    turboshaft_comparison::kUint32LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0))), blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                eq_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ne_constant,
            )
            .base,
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a == 0 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                22,
            ),
            unique_ptr_1a62::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test,
                >::internal_new_9afee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test {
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
            let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
            let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            );
            let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            );
            let mut cond = V::<WordWithBits<32>>::new_OpIndex(p0);
            for _ in 0..k {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(cond), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, blocka, blockb, branch_hint::kNone);
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blocka,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    eq_constant,
                )
                .base,
            );
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blockb,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ne_constant,
                )
                .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3415_c3415);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                43,
            ),
            __Cr_unique_ptr_3415_c3415::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test,
                >::internal_new_9668c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualZero_chain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0))), blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                eq_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ne_constant,
            )
            .base,
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a < 0 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a9a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_a9a2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test,
                >::internal_new_4d52c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32LessThanZero_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 100))), blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                eq_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ne_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6370);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_6370::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test,
                >::internal_new_f890f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32LessThan100_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_49197(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 100))), blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                eq_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ne_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9b19_f9b19);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                113,
            ),
            __Cr_unique_ptr_9b19_f9b19::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test,
                >::internal_new_854c2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32LessThanOrEqual100_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0)), blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                eq_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ne_constant,
            )
            .base,
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if 0 < a { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8808);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                134,
            ),
            unique_ptr_8808::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test,
                >::internal_new_79bb6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineZeroLessThanInt32_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, RawMachineAssemblerTester_i32::Int32GreaterThan(m, V::<WordWithBits<32>>::new_OpIndex(p0), AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)), blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                eq_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ne_constant,
            )
            .base,
        );
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let expect: i32 = if a > 0 { eq_constant } else { ne_constant };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, a));
            rt::check!(_cmp, V8_Fatal, c"expect == m.Call(a)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_56db_956db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                155,
            ),
            __Cr_unique_ptr_56db_956db::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test,
                >::internal_new_cffad());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32GreaterThanZero_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)), blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                eq_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ne_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_87bc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    176,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                176,
            ),
            unique_ptr_87bc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test,
                >::internal_new_8ddba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualP_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test {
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
                let p0 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    a,
                )
                .base;
                let p1 = RawMachineAssemblerTester_i32::Parameter(m, 0);
                let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                );
                let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                );
                if left == 1 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)), blocka, blockb, branch_hint::kNone);
                }
                if left == 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0)), blocka, blockb, branch_hint::kNone);
                }
                Assembler_LoadStoreSimplificationReducer::Bind(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                    blocka,
                    SourceLocation::CurrentIfDebug(),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        eq_constant,
                    )
                    .base,
                );
                Assembler_LoadStoreSimplificationReducer::Bind(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                    blockb,
                    SourceLocation::CurrentIfDebug(),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ne_constant,
                    )
                    .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09e0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    200,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                200,
            ),
            unique_ptr_09e0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test,
                >::internal_new_bced9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32EqualI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test {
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
            let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
            let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
            let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            );
            let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            );
            if op == 0 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)), blocka, blockb, branch_hint::kNone);
            }
            if op == 1 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)), blocka, blockb, branch_hint::kNone);
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blocka,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    eq_constant,
                )
                .base,
            );
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blockb,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ne_constant,
                )
                .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ced9_cced9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                228,
            ),
            __Cr_unique_ptr_ced9_cced9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test>>(
                    TestFactoryImpl::<TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test>::internal_new_b5272(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpP_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test {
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
                let p0 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    a,
                )
                .base;
                let p1 = RawMachineAssemblerTester_i32::Parameter(m, 0);
                let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                );
                let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                );
                if op == 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)), blocka, blockb, branch_hint::kNone);
                }
                if op == 1 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)), blocka, blockb, branch_hint::kNone);
                }
                Assembler_LoadStoreSimplificationReducer::Bind(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                    blocka,
                    SourceLocation::CurrentIfDebug(),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        eq_constant,
                    )
                    .base,
                );
                Assembler_LoadStoreSimplificationReducer::Bind(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                    blockb,
                    SourceLocation::CurrentIfDebug(),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ne_constant,
                    )
                    .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_61dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_61dd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test>>(
                    TestFactoryImpl::<TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test>::internal_new_24845(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpI_Test {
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
    pub gen_: unsafe fn(*mut CmpMaterializeBoolGen, *mut RawMachineAssemblerTester_i32, u32, u32),
    pub expected: unsafe fn(*mut CmpMaterializeBoolGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpMaterializeBoolGen),
    pub delete: unsafe fn(*mut CmpMaterializeBoolGen),
}

pub static CmpMaterializeBoolGen_VTABLE: rt::Const<(rt::VTable<CmpMaterializeBoolGen_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CmpMaterializeBoolGen_vtable {
            gen_: |p0, p1, p2, p3| unsafe {
                CmpMaterializeBoolGen::gen_(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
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
    pub unsafe fn new(op: TurboshaftComparison, i: bool) -> Self {
        let mut this = Self { base: BinopGen_i32::new(), w: CompareWrapper::new(op), invert: i };
        this.base.vptr = &raw const CmpMaterializeBoolGen_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester_i32, a: OpIndex, b: OpIndex) {
        let mut cond = (*this)
            .w
            .MakeNode(
                if m.is_null() {
                    std::ptr::null_mut::<Assembler_LoadStoreSimplificationReducer>()
                } else {
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer
                },
                a,
                b,
            )
            .base;
        if (*this).invert {
            cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0))).base;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
        );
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
    pub gen_: unsafe fn(*mut CmpBranchGen, *mut RawMachineAssemblerTester_i32, u32, u32),
    pub expected: unsafe fn(*mut CmpBranchGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpBranchGen),
    pub delete: unsafe fn(*mut CmpBranchGen),
}

pub static CmpBranchGen_VTABLE: rt::Const<(rt::VTable<CmpBranchGen_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CmpBranchGen_vtable {
        gen_: |p0, p1, p2, p3| unsafe { CmpBranchGen::gen_(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3)) },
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
    pub unsafe fn new(op: TurboshaftComparison, i: bool, t: bool, eq: i32, ne: i32) -> Self {
        let mut this = Self {
            base: BinopGen_i32::new(),
            w: CompareWrapper::new(op),
            invert: i,
            true_first: t,
            eq_constant: eq,
            ne_constant: ne,
        };
        this.base.vptr = &raw const CmpBranchGen_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester_i32, a: OpIndex, b: OpIndex) {
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let mut cond = (*this).w.MakeNode(
            if m.is_null() {
                std::ptr::null_mut::<Assembler_LoadStoreSimplificationReducer>()
            } else {
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer
            },
            a,
            b,
        );
        if (*this).invert {
            cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(cond), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, blocka, blockb, branch_hint::kNone);
        if (*this).true_first {
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blocka,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    (*this).eq_constant,
                )
                .base,
            );
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blockb,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    (*this).ne_constant,
                )
                .base,
            );
        } else {
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blockb,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    (*this).ne_constant,
                )
                .base,
            );
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                blocka,
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    (*this).eq_constant,
                )
                .base,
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
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(int32cmp_opcodes.p()) {
            let mut gen_ =
                CmpMaterializeBoolGen::new(*(int32cmp_opcodes.p() as *mut TurboshaftComparison).add(i), false);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53d0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_53d0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test,
                >::internal_new_0df21());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_materialized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_vtable {
    pub destroy:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub delete:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub SetUp:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub TearDown:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub TestBody:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_VTABLE:
    rt::Const<(
        rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(int32cmp_opcodes.p()) {
            let mut gen_ =
                CmpMaterializeBoolGen::new(*(int32cmp_opcodes.p() as *mut TurboshaftComparison).add(i), true);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_test_info_()
 {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_930d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                354,
            ),
            unique_ptr_930d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test,
                    >,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test,
                >::internal_new_bcd7e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverted_materialized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut TurboshaftComparison).offset(i as isize),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_163c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    363,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                363,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                363,
            ),
            unique_ptr_163c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test,
                >::internal_new_e346d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_true_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut TurboshaftComparison).offset(i as isize),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8411);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    372,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                372,
            ),
            unique_ptr_8411::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test,
                >::internal_new_b1840());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_branch_false_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_vtable {
    pub destroy:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub delete:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub TearDown:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub TestBody:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_VTABLE: rt::Const<
    (rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut TurboshaftComparison).offset(i as isize),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_test_info_()
 {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_2d12::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test,
                    >,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test,
                >::internal_new_4569f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_true_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_vtable {
    pub destroy:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub delete:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub SetUp:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub TearDown:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub TestBody:
        unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_VTABLE: rt::Const<
    (rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(int32cmp_opcodes.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(int32cmp_opcodes.p() as *mut TurboshaftComparison).offset(i as isize),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_test_info_()
 {
    *TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5c0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    390,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                390,
            ),
            unique_ptr_b5c0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test,
                    >,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test,
                >::internal_new_b13a8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32CmpAllInputShapes_inverse_branch_false_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let inf: f64 = f64::INFINITY;
        let nan: f64 = f64::NAN;
        let mut inputs: [f64; 6] = [0.0, 1.0, -1.0, -inf, inf, nan];
        let eq_constant: i32 = -1733;
        let ne_constant: i32 = 915118;
        let mut input_a: f64 = 0.0;
        let mut input_b: f64 = 0.0;
        let mut cmps: [CompareWrapper; 3] = [
            CompareWrapper::new(turboshaft_comparison::kFloat64Equal),
            CompareWrapper::new(turboshaft_comparison::kFloat64LessThan),
            CompareWrapper::new(turboshaft_comparison::kFloat64LessThanOrEqual),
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
                let a = RawMachineAssemblerTester_i32::LoadFromPointer(
                    m,
                    &raw mut input_a as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let b = RawMachineAssemblerTester_i32::LoadFromPointer(
                    m,
                    &raw mut input_b as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                );
                let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                );
                let mut cond = cmp.MakeNode(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer, a, b);
                if invert != 0 {
                    cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(cond), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, blocka, blockb, branch_hint::kNone);
                Assembler_LoadStoreSimplificationReducer::Bind(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                    blocka,
                    SourceLocation::CurrentIfDebug(),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        eq_constant,
                    )
                    .base,
                );
                Assembler_LoadStoreSimplificationReducer::Bind(
                    &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
                    blockb,
                    SourceLocation::CurrentIfDebug(),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                    &raw mut (*m)
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ne_constant,
                    )
                    .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_85da_485da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                398,
            ),
            __Cr_unique_ptr_85da_485da::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test,
                >::internal_new_97a08());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineFloat64Compares_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test {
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
        let a = RawMachineAssemblerTester_i32::LoadFromPointer(
            m,
            &raw mut input as *mut rt::c_void,
            MachineType::Int32(),
            0,
        );
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 1)));
        let equal = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(compare), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
        RawMachineAssemblerTester_i32::StoreToPointer(
            m,
            &raw mut input as *mut rt::c_void,
            machine_representation::kWord32,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                1,
            )
            .base,
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, equal, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                42,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base,
        );
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(42, CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>));
        rt::check!(_cmp, V8_Fatal, c"42 == m.Call()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5964);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                446,
            ),
            unique_ptr_5964::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test,
                >::internal_new_96ea5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineEffectLevel_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e07e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32AddLessThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    467,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                467,
            ),
            unique_ptr_e07e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test,
                >::internal_new_dc313());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32AddLessThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Int32GreaterThanOrEqual(
            m,
            V::<WordWithBits<32>>::new_OpIndex(add),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c84);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32AddGreaterThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    495,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                495,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                495,
            ),
            unique_ptr_1c84::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test,
                >::internal_new_18e34());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32AddGreaterThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Int32GreaterThan(
            m,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
            V::<WordWithBits<32>>::new_OpIndex(add),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6dde);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    522,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                522,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                522,
            ),
            unique_ptr_6dde::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test,
                >::internal_new_95fc8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3cf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    549,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                549,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                549,
            ),
            unique_ptr_a3cf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test,
                >::internal_new_0264d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_49197(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5402);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUWord32AddLessThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_5402::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test,
                >::internal_new_dc57e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUWord32AddLessThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Uint32GreaterThan(
            m,
            V::<WordWithBits<32>>::new_OpIndex(add),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4995);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineUWord32AddGreaterThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    603,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                603,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                603,
            ),
            unique_ptr_4995::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test,
                >::internal_new_30902());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUWord32AddGreaterThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Uint32GreaterThanOrEqual(
            m,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
            V::<WordWithBits<32>>::new_OpIndex(add),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfc1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    630,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                630,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                630,
            ),
            unique_ptr_dfc1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test,
                >::internal_new_f4c7b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ed9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    656,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                656,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                656,
            ),
            unique_ptr_2ed9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test,
                >::internal_new_1101f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e489);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32BitwiseAndLessThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    682,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                682,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                682,
            ),
            unique_ptr_e489::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test,
                >::internal_new_b3e59());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndLessThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Int32GreaterThanOrEqual(
            m,
            V::<WordWithBits<32>>::new_OpIndex(add),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da80);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchCombineWord32BitwiseAndGreaterThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    709,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                709,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                709,
            ),
            unique_ptr_da80::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test,
                    >,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test,
                >::internal_new_e31dc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineWord32BitwiseAndGreaterThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Int32GreaterThan(
            m,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
            V::<WordWithBits<32>>::new_OpIndex(add),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    735,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                735,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                735,
            ),
            unique_ptr_17d8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test,
                >::internal_new_ce0b4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroGreaterThanAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47a0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                761,
            ),
            unique_ptr_47a0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test,
                >::internal_new_9a4df());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineInt32ZeroLessThanOrEqualAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_49197(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a6b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    787,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                787,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                787,
            ),
            unique_ptr_3a6b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test,
                >::internal_new_73826());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32AndLessThanOrEqualZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Uint32GreaterThan(
            m,
            V::<WordWithBits<32>>::new_OpIndex(add),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8183);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    813,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                813,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                813,
            ),
            unique_ptr_8183::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test,
                >::internal_new_a1b40());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32AndGreaterThanZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = RawMachineAssemblerTester_i32::Uint32GreaterThanOrEqual(
            m,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            ),
            V::<WordWithBits<32>>::new_OpIndex(add),
        );
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9214);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    840,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                840,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                840,
            ),
            unique_ptr_9214::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test,
                >::internal_new_a1e3e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroGreaterThanOrEqualAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub SetUp: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub TearDown: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub TestBody: unsafe fn(*mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_vtable {
        destroy: TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test {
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
        let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p0), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(p1)).base;
        let compare = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(add));
        let blocka = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        let blockb = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, compare, blocka, blockb, branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blocka,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                t_constant,
            )
            .base,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*m).base_Assembler_LoadStoreSimplificationReducer,
            blockb,
            SourceLocation::CurrentIfDebug(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                f_constant,
            )
            .base,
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_test_info_() {
    *TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a792);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    866,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                866,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                866,
            ),
            unique_ptr_a792::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test>,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test,
                >::internal_new_cccdc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTest_BranchCombineUint32ZeroLessThanAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
