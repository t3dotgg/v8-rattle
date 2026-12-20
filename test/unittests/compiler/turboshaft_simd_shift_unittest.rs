// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-simd-shift-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest,
    UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
use crate::src::compiler::turboshaft::operations::Simd128ShiftOpKind;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_eq_impl_isize_isize;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::RawMachineAssemblerTesterVtable;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_i16, cmp_eq_impl_i8_i8};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn simd_is_supported() -> bool { CpuFeatures::supports_simd128() }

/// Tests for i8x16_shr_s (8-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 7).base; // lane_size - 1 for 8-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I8x16ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        rt::local!(src, rt::Align16<[i8; 16]>);
        (*src).0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        (*dst).0 = [0; 16];
        rt::local!(expected, rt::Align16<[i8; 16]>);
        for i in 0..16i32 {
            *(&raw mut (*expected).0 as *mut i8).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i8).offset(i as isize) as i32 >> 7) as i8;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..16i32 {
            let _cmp = cmp_eq_impl_i8_i8(
                *(&raw mut (*expected).0 as *mut i8).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i8).offset(i as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I8x16ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_shift_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for i8x16_shr_s (8-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 3).base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I8x16ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        rt::local!(src, rt::Align16<[i8; 16]>);
        (*src).0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        (*dst).0 = [0; 16];
        rt::local!(expected, rt::Align16<[i8; 16]>);
        for i in 0..16i32 {
            *(&raw mut (*expected).0 as *mut i8).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i8).offset(i as isize) as i32 >> 3) as i8;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..16i32 {
            let _cmp = cmp_eq_impl_i8_i8(
                *(&raw mut (*expected).0 as *mut i8).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i8).offset(i as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I8x16ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_shift_non_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer(), MachineType::Int32()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let shift = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 2);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I8x16ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        rt::local!(src, rt::Align16<[i8; 16]>);
        (*src).0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        (*dst).0 = [0; 16];
        {
            rt::local!(t, [i32; 7]);
            *(t as *mut i32) = 0;
            *(t as *mut i32).add(1) = 1;
            *(t as *mut i32).add(2) = 3;
            *(t as *mut i32).add(3) = 7;
            *(t as *mut i32).add(4) = 8;
            *(t as *mut i32).add(5) = 9;
            *(t as *mut i32).add(6) = 15;
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 7 };
            for s in rt::values(range.begin(), range.end()) {
                rt::local!(expected, rt::Align16<[i8; 16]>);
                for i in 0..16i32 {
                    *(&raw mut (*expected).0 as *mut i8).offset(i as isize) =
                        (*(&raw mut (*src).0 as *mut i8).offset(i as isize) as i32).wrapping_shr((s % 8) as u32) as i8;
                }
                CallHelper::<i32>::call_8::<*mut rt::c_void, *mut rt::c_void, i32>(
                    m as *mut CallHelper<i32>,
                    &raw mut (*src).0 as *mut rt::c_void,
                    &raw mut (*dst).0 as *mut rt::c_void,
                    s,
                );
                for i in 0..16i32 {
                    let _cmp = cmp_eq_impl_i8_i8(
                        *(&raw mut (*expected).0 as *mut i8).offset(i as isize),
                        *(&raw mut (*dst).0 as *mut i8).offset(i as isize),
                    );
                    rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
                }
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I8x16ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest>,
                >(TestFactoryImplVtable::<
                    TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest,
                >::new_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_variable_shift_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_VARIABLE_SHIFT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_VARIABLE_SHIFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests for i16x8_shr_s (16-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 15).base; // lane_size - 1 for 16-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I16x8ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        rt::local!(src, rt::Align16<[i16; 8]>);
        (*src).0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        (*dst).0 = [0; 8];
        rt::local!(expected, rt::Align16<[i16; 8]>);
        for i in 0..8i32 {
            *(&raw mut (*expected).0 as *mut i16).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i16).offset(i as isize) as i32 >> 15) as i16;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..8i32 {
            let _cmp = cmp_eq_impl_i16(
                *(&raw mut (*expected).0 as *mut i16).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i16).offset(i as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I16x8ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for i16x8_shr_s (16-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 7).base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I16x8ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        rt::local!(src, rt::Align16<[i16; 8]>);
        (*src).0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        (*dst).0 = [0; 8];
        rt::local!(expected, rt::Align16<[i16; 8]>);
        for i in 0..8i32 {
            *(&raw mut (*expected).0 as *mut i16).offset(i as isize) =
                (*(&raw mut (*src).0 as *mut i16).offset(i as isize) as i32 >> 7) as i16;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut (*src).0 as *mut rt::c_void,
            &raw mut (*dst).0 as *mut rt::c_void,
        );
        for i in 0..8i32 {
            let _cmp = cmp_eq_impl_i16(
                *(&raw mut (*expected).0 as *mut i16).offset(i as isize),
                *(&raw mut (*dst).0 as *mut i16).offset(i as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I16x8ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                146,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_non_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer(), MachineType::Int32()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let shift = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 2);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I16x8ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        rt::local!(src, rt::Align16<[i16; 8]>);
        (*src).0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        (*dst).0 = [0; 8];
        {
            rt::local!(t, [i32; 7]);
            *(t as *mut i32) = 0;
            *(t as *mut i32).add(1) = 1;
            *(t as *mut i32).add(2) = 7;
            *(t as *mut i32).add(3) = 15;
            *(t as *mut i32).add(4) = 16;
            *(t as *mut i32).add(5) = 17;
            *(t as *mut i32).add(6) = 31;
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 7 };
            for s in rt::values(range.begin(), range.end()) {
                rt::local!(expected, rt::Align16<[i16; 8]>);
                for i in 0..8i32 {
                    *(&raw mut (*expected).0 as *mut i16).offset(i as isize) =
                        (*(&raw mut (*src).0 as *mut i16).offset(i as isize) as i32).wrapping_shr((s % 16) as u32)
                            as i16;
                }
                CallHelper::<i32>::call_8::<*mut rt::c_void, *mut rt::c_void, i32>(
                    m as *mut CallHelper<i32>,
                    &raw mut (*src).0 as *mut rt::c_void,
                    &raw mut (*dst).0 as *mut rt::c_void,
                    s,
                );
                for i in 0..8i32 {
                    let _cmp = cmp_eq_impl_i16(
                        *(&raw mut (*expected).0 as *mut i16).offset(i as isize),
                        *(&raw mut (*dst).0 as *mut i16).offset(i as isize),
                    );
                    rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
                }
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I16x8ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest>,
                >(TestFactoryImplVtable::<
                    TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest,
                >::new_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_variable_shift_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_VARIABLE_SHIFT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_VARIABLE_SHIFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests for i32x4_shr_s (32-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 31).base; // lane_size - 1 for 32-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I32x4ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [-2147483647 - 1, -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0; 4];
        let mut expected = rt::room!(rt::Align16<[i32; 4]>);
        for i in 0..4i32 {
            *(&raw mut expected.0 as *mut i32).offset(i as isize) =
                *(&raw mut src.0 as *mut i32).offset(i as isize) >> 31;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..4i32 {
            check_eq!(
                *(&raw mut expected.0 as *mut i32).offset(i as isize),
                *(&raw mut dst.0 as *mut i32).offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I32x4ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                207,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for i32x4_shr_s (32-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 16).base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I32x4ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [-2147483647 - 1, -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0; 4];
        let mut expected = rt::room!(rt::Align16<[i32; 4]>);
        for i in 0..4i32 {
            *(&raw mut expected.0 as *mut i32).offset(i as isize) =
                *(&raw mut src.0 as *mut i32).offset(i as isize) >> 16;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..4i32 {
            check_eq!(
                *(&raw mut expected.0 as *mut i32).offset(i as isize),
                *(&raw mut dst.0 as *mut i32).offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I32x4ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                235,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_non_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer(), MachineType::Int32()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let shift = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 2);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I32x4ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [-2147483647 - 1, -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0; 4];
        {
            rt::local!(t, [i32; 7]);
            *(t as *mut i32) = 0;
            *(t as *mut i32).add(1) = 1;
            *(t as *mut i32).add(2) = 16;
            *(t as *mut i32).add(3) = 31;
            *(t as *mut i32).add(4) = 32;
            *(t as *mut i32).add(5) = 33;
            *(t as *mut i32).add(6) = 63;
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 7 };
            for s in rt::values(range.begin(), range.end()) {
                let mut expected = rt::room!(rt::Align16<[i32; 4]>);
                for i in 0..4i32 {
                    *(&raw mut expected.0 as *mut i32).offset(i as isize) =
                        (*(&raw mut src.0 as *mut i32).offset(i as isize)).wrapping_shr((s % 32) as u32);
                }
                CallHelper::<i32>::call_8::<*mut rt::c_void, *mut rt::c_void, i32>(
                    m as *mut CallHelper<i32>,
                    &raw mut src.0 as *mut rt::c_void,
                    &raw mut dst.0 as *mut rt::c_void,
                    s,
                );
                for i in 0..4i32 {
                    check_eq!(
                        *(&raw mut expected.0 as *mut i32).offset(i as isize),
                        *(&raw mut dst.0 as *mut i32).offset(i as isize),
                        c"expected[i] == dst[i]"
                    );
                }
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I32x4ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                263,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest>,
                >(TestFactoryImplVtable::<
                    TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest,
                >::new_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_variable_shift_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_VARIABLE_SHIFT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_VARIABLE_SHIFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests for i64x2_shr_s (64-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 63).base; // lane_size - 1 for 64-bit lane
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I64x2ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX - 1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0; 2];
        let mut expected = rt::room!(rt::Align16<[isize; 2]>);
        for i in 0..2i32 {
            *(&raw mut expected.0 as *mut isize).offset(i as isize) =
                *(&raw mut src.0 as *mut isize).offset(i as isize) >> 63;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..2i32 {
            let _cmp = cmp_eq_impl_isize_isize(
                *(&raw mut expected.0 as *mut isize).offset(i as isize),
                *(&raw mut dst.0 as *mut isize).offset(i as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I64x2ShrS_ShiftMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                296,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests for i64x2_shr_s (64-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let shift = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base;
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I64x2ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX - 1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0; 2];
        let mut expected = rt::room!(rt::Align16<[isize; 2]>);
        for i in 0..2i32 {
            *(&raw mut expected.0 as *mut isize).offset(i as isize) =
                *(&raw mut src.0 as *mut isize).offset(i as isize) >> 32;
        }
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            m as *mut CallHelper<i32>,
            &raw mut src.0 as *mut rt::c_void,
            &raw mut dst.0 as *mut rt::c_void,
        );
        for i in 0..2i32 {
            let _cmp = cmp_eq_impl_isize_isize(
                *(&raw mut expected.0 as *mut isize).offset(i as isize),
                *(&raw mut dst.0 as *mut isize).offset(i as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I64x2ShrS_ShiftNonMaxImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                325,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest>>(TestFactoryImplVtable::<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_non_max_immediate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Pointer(), MachineType::Pointer(), MachineType::Int32()));
        let src_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
        let dst_ptr = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
        let shift = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 2);
        let input = RawMachineAssemblerTesterVtable::<i32>::load(m, MachineType::Simd128(), src_ptr);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::simd128_shift(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<WordWithBits<128>>::from_op_index(input), V::<WordWithBits<32>>::from_op_index(shift), Simd128ShiftOpKind::I64x2ShrS).base;
        RawMachineAssemblerTesterVtable::<i32>::store(
            m,
            MachineRepresentation::Simd128,
            dst_ptr,
            result,
            WriteBarrierKind::NoWriteBarrier,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX - 1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0; 2];
        {
            rt::local!(t, [i32; 7]);
            *(t as *mut i32) = 0;
            *(t as *mut i32).add(1) = 1;
            *(t as *mut i32).add(2) = 32;
            *(t as *mut i32).add(3) = 63;
            *(t as *mut i32).add(4) = 64;
            *(t as *mut i32).add(5) = 65;
            *(t as *mut i32).add(6) = 127;
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 7 };
            for s in rt::values(range.begin(), range.end()) {
                let mut expected = rt::room!(rt::Align16<[isize; 2]>);
                for i in 0..2i32 {
                    *(&raw mut expected.0 as *mut isize).offset(i as isize) =
                        (*(&raw mut src.0 as *mut isize).offset(i as isize)).wrapping_shr((s % 64) as u32);
                }
                CallHelper::<i32>::call_8::<*mut rt::c_void, *mut rt::c_void, i32>(
                    m as *mut CallHelper<i32>,
                    &raw mut src.0 as *mut rt::c_void,
                    &raw mut dst.0 as *mut rt::c_void,
                    s,
                );
                for i in 0..2i32 {
                    let _cmp = cmp_eq_impl_isize_isize(
                        *(&raw mut expected.0 as *mut isize).offset(i as isize),
                        *(&raw mut dst.0 as *mut isize).offset(i as isize),
                    );
                    rt::check!(_cmp, v8_fatal, c"expected[i] == dst[i]");
                }
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TurboshaftSimdShiftTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimdShift_I64x2ShrS_VariableShift".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".as_ptr(),
                354,
            ),
            UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest>,
                >(TestFactoryImplVtable::<
                    TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest,
                >::new_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_variable_shift_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_VARIABLE_SHIFT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest),
    pub delete: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest),
    pub set_up: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest),
    pub tear_down: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest),
    pub test_body: unsafe fn(*mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest),
    pub setup: unsafe fn(
        *mut TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_VARIABLE_SHIFT_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTestVtable {
        destroy: TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
