// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-simd-shift-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_19bf_919bf, __Cr_unique_ptr_59fa_e59fa, make_unique_T_712, unique_ptr_3c43, unique_ptr_416b,
    unique_ptr_440e, unique_ptr_54d9, unique_ptr_58a7, unique_ptr_64d4, unique_ptr_7543, unique_ptr_de1d,
    unique_ptr_fb9c, unique_ptr_ff85,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_d0d1d};
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_379c, ReducerBase};
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
use crate::src::compiler::turboshaft::operations::simd128_shift_op_kind;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::RawMachineAssemblerTester_i32;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_i16_i16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn SimdIsSupported() -> bool { CpuFeatures::SupportsSimd128() }

/// Tests for I8x16ShrS (8-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            7,
        )
        .base; // lane_size - 1 for 8-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI8x16ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        rt::local!(src, rt::Align16<[i8; 16]>);
        (*src).0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        (*dst).0 = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        rt::local!(expected, rt::Align16<[i8; 16]>);
        for i in 0..16i32 {
            *(&raw mut (*expected).0 as *mut i8).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i8).offset(i as isize) as i32 >> 7) as i8;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..16i32 {
            let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                *(&raw mut (*expected).0 as *mut i8).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i8).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for I8x16ShrS (8-bit lane signed right shift)
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c43);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I8x16ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_3c43::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test,
                >::internal_new_de316());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            3,
        )
        .base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI8x16ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        rt::local!(src, rt::Align16<[i8; 16]>);
        (*src).0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        (*dst).0 = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        rt::local!(expected, rt::Align16<[i8; 16]>);
        for i in 0..16i32 {
            *(&raw mut (*expected).0 as *mut i8).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i8).offset(i as isize) as i32 >> 3) as i8;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..16i32 {
            let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                *(&raw mut (*expected).0 as *mut i8).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i8).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7543);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I8x16ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_7543::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test,
                >::internal_new_693e0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_ShiftNonMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_376f(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let shift = RawMachineAssemblerTester_i32::Parameter(m, 2);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI8x16ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        rt::local!(src, rt::Align16<[i8; 16]>);
        (*src).0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        (*dst).0 = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        {
            rt::local!(t_1, [i32; 7]);
            *(t_1 as *mut i32) = 0;
            *(t_1 as *mut i32).add(1) = 1;
            *(t_1 as *mut i32).add(2) = 3;
            *(t_1 as *mut i32).add(3) = 7;
            *(t_1 as *mut i32).add(4) = 8;
            *(t_1 as *mut i32).add(5) = 9;
            *(t_1 as *mut i32).add(6) = 15;
            let range_1 = initializer_list::<i32> { __begin_: t_1 as *const i32, __size_: 7 };
            for s in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(expected, rt::Align16<[i8; 16]>);
                for i in 0..16i32 {
                    *(&raw mut (*expected).0 as *mut i8).offset(i as isize) =
                        (*(&raw mut (*src).0 as *mut i8).offset(i as isize) as i32).wrapping_shr((s % 8) as u32) as i8;
                }
                CallHelper::<i32>::Call_void_ptr_void_ptr_i32(
                    m as *mut CallHelper<i32>,
                    &raw mut (*src).0 as *mut rt::c_void,
                    &raw mut (*dst).0 as *mut rt::c_void,
                    s,
                );
                for i in 0..16i32 {
                    let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                        *(&raw mut (*expected).0 as *mut i8).offset(i as isize),
                        *(&raw mut (*dst).0 as *mut i8).offset(i as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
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
            &raw const TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb9c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I8x16ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_fb9c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test,
                >::internal_new_164ae());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I8x16ShrS_VariableShift_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

/// Tests for I16x8ShrS (16-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            15,
        )
        .base; // lane_size - 1 for 16-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI16x8ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        rt::local!(src, rt::Align16<[i16; 8]>);
        (*src).0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        (*dst).0 = [0, 0, 0, 0, 0, 0, 0, 0];
        rt::local!(expected, rt::Align16<[i16; 8]>);
        for i in 0..8i32 {
            *(&raw mut (*expected).0 as *mut i16).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i16).offset(i as isize) as i32 >> 15) as i16;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..8i32 {
            let _cmp = CmpEQImpl_i16_i16(
                *(&raw mut (*expected).0 as *mut i16).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i16).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for I16x8ShrS (16-bit lane signed right shift)
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I16x8ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                118,
            ),
            unique_ptr_ff85::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test,
                >::internal_new_25b01());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            7,
        )
        .base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI16x8ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        rt::local!(src, rt::Align16<[i16; 8]>);
        (*src).0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        (*dst).0 = [0, 0, 0, 0, 0, 0, 0, 0];
        rt::local!(expected, rt::Align16<[i16; 8]>);
        for i in 0..8i32 {
            *(&raw mut (*expected).0 as *mut i16).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i16).offset(i as isize) as i32 >> 7) as i16;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..8i32 {
            let _cmp = CmpEQImpl_i16_i16(
                *(&raw mut (*expected).0 as *mut i16).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i16).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64d4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I16x8ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_64d4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test,
                >::internal_new_ce4bc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_ShiftNonMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_376f(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let shift = RawMachineAssemblerTester_i32::Parameter(m, 2);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI16x8ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        rt::local!(src, rt::Align16<[i16; 8]>);
        (*src).0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        (*dst).0 = [0, 0, 0, 0, 0, 0, 0, 0];
        {
            rt::local!(t_1, [i32; 7]);
            *(t_1 as *mut i32) = 0;
            *(t_1 as *mut i32).add(1) = 1;
            *(t_1 as *mut i32).add(2) = 7;
            *(t_1 as *mut i32).add(3) = 15;
            *(t_1 as *mut i32).add(4) = 16;
            *(t_1 as *mut i32).add(5) = 17;
            *(t_1 as *mut i32).add(6) = 31;
            let range_1 = initializer_list::<i32> { __begin_: t_1 as *const i32, __size_: 7 };
            for s in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(expected, rt::Align16<[i16; 8]>);
                for i in 0..8i32 {
                    *(&raw mut (*expected).0 as *mut i16).offset(i as isize) =
                        (*(&raw mut (*src).0 as *mut i16).offset(i as isize) as i32).wrapping_shr((s % 16) as u32)
                            as i16;
                }
                CallHelper::<i32>::Call_void_ptr_void_ptr_i32(
                    m as *mut CallHelper<i32>,
                    &raw mut (*src).0 as *mut rt::c_void,
                    &raw mut (*dst).0 as *mut rt::c_void,
                    s,
                );
                for i in 0..8i32 {
                    let _cmp = CmpEQImpl_i16_i16(
                        *(&raw mut (*expected).0 as *mut i16).offset(i as isize),
                        *(&raw mut (*dst).0 as *mut i16).offset(i as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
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
            &raw const TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_440e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I16x8ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_440e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test,
                >::internal_new_6f9f1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I16x8ShrS_VariableShift_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

/// Tests for I32x4ShrS (32-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            31,
        )
        .base; // lane_size - 1 for 32-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI32x4ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [(-2147483647i32).wrapping_sub(1), -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0, 0, 0, 0];
        let mut expected = rt::room!(rt::Align16<[i32; 4]>);
        for i in 0..4i32 {
            *(&raw mut expected.0 as *mut i32).offset(i as isize) =
                *(&raw mut src.0 as *mut i32).offset(i as isize) >> 31;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..4i32 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *(&raw mut expected.0 as *mut i32).offset(i as isize),
                *(&raw mut dst.0 as *mut i32).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for I32x4ShrS (32-bit lane signed right shift)
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_59fa_e59fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I32x4ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                207,
            ),
            __Cr_unique_ptr_59fa_e59fa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test,
                >::internal_new_d6266());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            16,
        )
        .base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI32x4ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [(-2147483647i32).wrapping_sub(1), -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0, 0, 0, 0];
        let mut expected = rt::room!(rt::Align16<[i32; 4]>);
        for i in 0..4i32 {
            *(&raw mut expected.0 as *mut i32).offset(i as isize) =
                *(&raw mut src.0 as *mut i32).offset(i as isize) >> 16;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..4i32 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *(&raw mut expected.0 as *mut i32).offset(i as isize),
                *(&raw mut dst.0 as *mut i32).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_54d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I32x4ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                235,
            ),
            unique_ptr_54d9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test,
                >::internal_new_3ef1f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_ShiftNonMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_376f(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let shift = RawMachineAssemblerTester_i32::Parameter(m, 2);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI32x4ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [(-2147483647i32).wrapping_sub(1), -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0, 0, 0, 0];
        {
            rt::local!(t_1, [i32; 7]);
            *(t_1 as *mut i32) = 0;
            *(t_1 as *mut i32).add(1) = 1;
            *(t_1 as *mut i32).add(2) = 16;
            *(t_1 as *mut i32).add(3) = 31;
            *(t_1 as *mut i32).add(4) = 32;
            *(t_1 as *mut i32).add(5) = 33;
            *(t_1 as *mut i32).add(6) = 63;
            let range_1 = initializer_list::<i32> { __begin_: t_1 as *const i32, __size_: 7 };
            for s in rt::values(range_1.begin(), range_1.end()) {
                let mut expected = rt::room!(rt::Align16<[i32; 4]>);
                for i in 0..4i32 {
                    *(&raw mut expected.0 as *mut i32).offset(i as isize) =
                        (*(&raw mut src.0 as *mut i32).offset(i as isize)).wrapping_shr((s % 32) as u32);
                }
                CallHelper::<i32>::Call_void_ptr_void_ptr_i32(
                    m as *mut CallHelper<i32>,
                    &raw mut src.0 as *mut rt::c_void,
                    &raw mut dst.0 as *mut rt::c_void,
                    s,
                );
                for i in 0..4i32 {
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(
                        *(&raw mut expected.0 as *mut i32).offset(i as isize),
                        *(&raw mut dst.0 as *mut i32).offset(i as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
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
            &raw const TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_19bf_919bf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I32x4ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                263,
            ),
            __Cr_unique_ptr_19bf_919bf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test,
                >::internal_new_8c2a4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I32x4ShrS_VariableShift_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

/// Tests for I64x2ShrS (64-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            63,
        )
        .base; // lane_size - 1 for 64-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI64x2ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX).wrapping_sub(1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0, 0];
        let mut expected = rt::room!(rt::Align16<[isize; 2]>);
        for i in 0..2i32 {
            *(&raw mut expected.0 as *mut isize).offset(i as isize) =
                *(&raw mut src.0 as *mut isize).offset(i as isize) >> 63;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..2i32 {
            let _cmp = CmpEQImpl_isize_isize(
                *(&raw mut expected.0 as *mut isize).offset(i as isize),
                *(&raw mut dst.0 as *mut isize).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for I64x2ShrS (64-bit lane signed right shift)
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_58a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I64x2ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    296,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                296,
            ),
            unique_ptr_58a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test,
                >::internal_new_337ac());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI64x2ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX).wrapping_sub(1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0, 0];
        let mut expected = rt::room!(rt::Align16<[isize; 2]>);
        for i in 0..2i32 {
            *(&raw mut expected.0 as *mut isize).offset(i as isize) =
                *(&raw mut src.0 as *mut isize).offset(i as isize) >> 32;
        }
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..2i32 {
            let _cmp = CmpEQImpl_isize_isize(
                *(&raw mut expected.0 as *mut isize).offset(i as isize),
                *(&raw mut dst.0 as *mut isize).offset(i as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de1d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I64x2ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    325,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                325,
            ),
            unique_ptr_de1d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test,
                >::internal_new_e92e3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_ShiftNonMaxImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_vtable {
        destroy: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SimdIsSupported() {
            return;
        }
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_376f(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let src_ptr = RawMachineAssemblerTester_i32::Parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTester_i32::Parameter(m, 1);
        let shift = RawMachineAssemblerTester_i32::Parameter(m, 2);
        let input = RawMachineAssemblerTester_i32::Load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_497d1(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<WordWithBits<128>>::new_OpIndex(input), V::<WordWithBits<32>>::new_OpIndex(shift), simd128_shift_op_kind::kI64x2ShrS).base;
        RawMachineAssemblerTester_i32::Store(m, machine_representation::kSimd128, dst_ptr, result, kNoWriteBarrier);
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
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX).wrapping_sub(1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0, 0];
        {
            rt::local!(t_1, [i32; 7]);
            *(t_1 as *mut i32) = 0;
            *(t_1 as *mut i32).add(1) = 1;
            *(t_1 as *mut i32).add(2) = 32;
            *(t_1 as *mut i32).add(3) = 63;
            *(t_1 as *mut i32).add(4) = 64;
            *(t_1 as *mut i32).add(5) = 65;
            *(t_1 as *mut i32).add(6) = 127;
            let range_1 = initializer_list::<i32> { __begin_: t_1 as *const i32, __size_: 7 };
            for s in rt::values(range_1.begin(), range_1.end()) {
                let mut expected = rt::room!(rt::Align16<[isize; 2]>);
                for i in 0..2i32 {
                    *(&raw mut expected.0 as *mut isize).offset(i as isize) =
                        (*(&raw mut src.0 as *mut isize).offset(i as isize)).wrapping_shr((s % 64) as u32);
                }
                CallHelper::<i32>::Call_void_ptr_void_ptr_i32(
                    m as *mut CallHelper<i32>,
                    &raw mut src.0 as *mut rt::c_void,
                    &raw mut dst.0 as *mut rt::c_void,
                    s,
                );
                for i in 0..2i32 {
                    let _cmp = CmpEQImpl_isize_isize(
                        *(&raw mut expected.0 as *mut isize).offset(i as isize),
                        *(&raw mut dst.0 as *mut isize).offset(i as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"expected[i] == dst[i]");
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
            &raw const TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_test_info_() {
    *TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_416b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimdShift_I64x2ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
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
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                354,
            ),
            unique_ptr_416b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test,
                >::internal_new_b537e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTest_SimdShift_I64x2ShrS_VariableShift_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
