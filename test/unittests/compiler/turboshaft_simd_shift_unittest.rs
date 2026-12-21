// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-simd-shift-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::turboshaft::index::V;
use crate::src::compiler::turboshaft::operations::Simd128ShiftOpKind;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::RawMachineAssemblerTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn simd_is_supported() -> bool { CpuFeatures::supports_simd128() }

/// Tests for i8x16_shr_s (8-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(7).base; // lane_size - 1 for 8-bit lane
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I8x16ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        rt::local!(src, rt::Align16<[i8; 16]>);
        src.m().0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        dst.m().0 = [0; 16];
        rt::local!(expected, rt::Align16<[i8; 16]>);
        for i in 0..16i32 {
            *(*expected).0.p().cast::<i8>().offset(i as isize).m() =
                (*(*src).0.p().cast::<i8>().offset(i as isize) as i32 >> 7) as i8;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>((*src).0.p().cast(), (*dst).0.p().cast());
        for i in 0..16i32 {
            check_eq!(
                *(*expected).0.p().cast::<i8>().offset(i as isize),
                *(*dst).0.p().cast::<i8>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I8x16ShrS_ShiftMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 26), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_shift_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE));
        // Tests for i8x16_shr_s (8-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(3).base;
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I8x16ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        rt::local!(src, rt::Align16<[i8; 16]>);
        src.m().0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        dst.m().0 = [0; 16];
        rt::local!(expected, rt::Align16<[i8; 16]>);
        for i in 0..16i32 {
            *(*expected).0.p().cast::<i8>().offset(i as isize).m() =
                (*(*src).0.p().cast::<i8>().offset(i as isize) as i32 >> 3) as i8;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>((*src).0.p().cast(), (*dst).0.p().cast());
        for i in 0..16i32 {
            check_eq!(
                *(*expected).0.p().cast::<i8>().offset(i as isize),
                *(*dst).0.p().cast::<i8>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I8x16ShrS_ShiftNonMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 55), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_shift_non_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI8x16ShrSShiftNonMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_3_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer(),
                MachineType::Int32()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let shift = m.parameter(2);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I8x16ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        rt::local!(src, rt::Align16<[i8; 16]>);
        src.m().0 = [-128, -64, -1, 0, 1, 64, 127, -5, 10, -100, 120, -127, 42, -42, 0, 127];
        rt::local!(dst, rt::Align16<[i8; 16]>);
        dst.m().0 = [0; 16];
        rt::local!(t, [i32; 7]);
        *t.cast::<i32>().m() = 0;
        *t.cast::<i32>().add(1).m() = 1;
        *t.cast::<i32>().add(2).m() = 3;
        *t.cast::<i32>().add(3).m() = 7;
        *t.cast::<i32>().add(4).m() = 8;
        *t.cast::<i32>().add(5).m() = 9;
        *t.cast::<i32>().add(6).m() = 15;
        let range = initializer_list::<i32>::of(t.raw());
        for s in rt::values(range.begin(), range.end()) {
            rt::local!(expected, rt::Align16<[i8; 16]>);
            for i in 0..16i32 {
                *(*expected).0.p().cast::<i8>().offset(i as isize).m() =
                    (*(*src).0.p().cast::<i8>().offset(i as isize) as i32).wrapping_shr((s % 8) as u32) as i8;
            }
            m.call_with_3_args::<Ptr<rt::c_void>, Ptr<rt::c_void>, i32, *mut rt::c_void, *mut rt::c_void, i32>(
                (*src).0.p().cast(),
                (*dst).0.p().cast(),
                s,
            );
            for i in 0..16i32 {
                check_eq!(
                    *(*expected).0.p().cast::<i8>().offset(i as isize),
                    *(*dst).0.p().cast::<i8>().offset(i as isize),
                    c"expected[i] == dst[i]"
                );
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I8x16ShrS_VariableShift".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 84)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 84), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 84), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest>::new_turboshaft_simd_shift_test_simd_shift_i8x16_shr_s_variable_shift_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I8X16_SHR_S_VARIABLE_SHIFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI8x16ShrSVariableShiftTestVtable {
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

/// Tests for i16x8_shr_s (16-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(15).base; // lane_size - 1 for 16-bit lane
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I16x8ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        rt::local!(src, rt::Align16<[i16; 8]>);
        src.m().0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        dst.m().0 = [0; 8];
        rt::local!(expected, rt::Align16<[i16; 8]>);
        for i in 0..8i32 {
            *(*expected).0.p().cast::<i16>().offset(i as isize).m() =
                (*(*src).0.p().cast::<i16>().offset(i as isize) as i32 >> 15) as i16;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>((*src).0.p().cast(), (*dst).0.p().cast());
        for i in 0..8i32 {
            check_eq!(
                *(*expected).0.p().cast::<i16>().offset(i as isize),
                *(*dst).0.p().cast::<i16>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I16x8ShrS_ShiftMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 118)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 118), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 118), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE));
        // Tests for i16x8_shr_s (16-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(7).base;
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I16x8ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        rt::local!(src, rt::Align16<[i16; 8]>);
        src.m().0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        dst.m().0 = [0; 8];
        rt::local!(expected, rt::Align16<[i16; 8]>);
        for i in 0..8i32 {
            *(*expected).0.p().cast::<i16>().offset(i as isize).m() =
                (*(*src).0.p().cast::<i16>().offset(i as isize) as i32 >> 7) as i16;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>((*src).0.p().cast(), (*dst).0.p().cast());
        for i in 0..8i32 {
            check_eq!(
                *(*expected).0.p().cast::<i16>().offset(i as isize),
                *(*dst).0.p().cast::<i16>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I16x8ShrS_ShiftNonMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 146)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 146), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 146), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_shift_non_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI16x8ShrSShiftNonMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_3_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer(),
                MachineType::Int32()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let shift = m.parameter(2);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I16x8ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        rt::local!(src, rt::Align16<[i16; 8]>);
        src.m().0 = [-32768, -16384, -1, 0, 1, 16384, 32767, -42];
        rt::local!(dst, rt::Align16<[i16; 8]>);
        dst.m().0 = [0; 8];
        rt::local!(t, [i32; 7]);
        *t.cast::<i32>().m() = 0;
        *t.cast::<i32>().add(1).m() = 1;
        *t.cast::<i32>().add(2).m() = 7;
        *t.cast::<i32>().add(3).m() = 15;
        *t.cast::<i32>().add(4).m() = 16;
        *t.cast::<i32>().add(5).m() = 17;
        *t.cast::<i32>().add(6).m() = 31;
        let range = initializer_list::<i32>::of(t.raw());
        for s in rt::values(range.begin(), range.end()) {
            rt::local!(expected, rt::Align16<[i16; 8]>);
            for i in 0..8i32 {
                *(*expected).0.p().cast::<i16>().offset(i as isize).m() =
                    (*(*src).0.p().cast::<i16>().offset(i as isize) as i32).wrapping_shr((s % 16) as u32) as i16;
            }
            m.call_with_3_args::<Ptr<rt::c_void>, Ptr<rt::c_void>, i32, *mut rt::c_void, *mut rt::c_void, i32>(
                (*src).0.p().cast(),
                (*dst).0.p().cast(),
                s,
            );
            for i in 0..8i32 {
                check_eq!(
                    *(*expected).0.p().cast::<i16>().offset(i as isize),
                    *(*dst).0.p().cast::<i16>().offset(i as isize),
                    c"expected[i] == dst[i]"
                );
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I16x8ShrS_VariableShift".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 174), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest>::new_turboshaft_simd_shift_test_simd_shift_i16x8_shr_s_variable_shift_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I16X8_SHR_S_VARIABLE_SHIFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI16x8ShrSVariableShiftTestVtable {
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

/// Tests for i32x4_shr_s (32-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(31).base; // lane_size - 1 for 32-bit lane
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I32x4ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [-2147483647 - 1, -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0; 4];
        let mut expected = rt::room!(rt::Align16<[i32; 4]>);
        for i in 0..4i32 {
            *expected.0.p().cast::<i32>().offset(i as isize).m() = *src.0.p().cast::<i32>().offset(i as isize) >> 31;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(src.0.p().cast(), dst.0.p().cast());
        for i in 0..4i32 {
            check_eq!(
                *expected.0.p().cast::<i32>().offset(i as isize),
                *dst.0.p().cast::<i32>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I32x4ShrS_ShiftMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 207)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 207), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE));
        // Tests for i32x4_shr_s (32-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(16).base;
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I32x4ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [-2147483647 - 1, -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0; 4];
        let mut expected = rt::room!(rt::Align16<[i32; 4]>);
        for i in 0..4i32 {
            *expected.0.p().cast::<i32>().offset(i as isize).m() = *src.0.p().cast::<i32>().offset(i as isize) >> 16;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(src.0.p().cast(), dst.0.p().cast());
        for i in 0..4i32 {
            check_eq!(
                *expected.0.p().cast::<i32>().offset(i as isize),
                *dst.0.p().cast::<i32>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I32x4ShrS_ShiftNonMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 235)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 235), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 235), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_shift_non_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI32x4ShrSShiftNonMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_3_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer(),
                MachineType::Int32()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let shift = m.parameter(2);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I32x4ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        let mut src = rt::room!(rt::Align16<[i32; 4]>);
        src.0 = [-2147483647 - 1, -1000, 0, i32::MAX];
        let mut dst = rt::room!(rt::Align16<[i32; 4]>);
        dst.0 = [0; 4];
        rt::local!(t, [i32; 7]);
        *t.cast::<i32>().m() = 0;
        *t.cast::<i32>().add(1).m() = 1;
        *t.cast::<i32>().add(2).m() = 16;
        *t.cast::<i32>().add(3).m() = 31;
        *t.cast::<i32>().add(4).m() = 32;
        *t.cast::<i32>().add(5).m() = 33;
        *t.cast::<i32>().add(6).m() = 63;
        let range = initializer_list::<i32>::of(t.raw());
        for s in rt::values(range.begin(), range.end()) {
            let mut expected = rt::room!(rt::Align16<[i32; 4]>);
            for i in 0..4i32 {
                *expected.0.p().cast::<i32>().offset(i as isize).m() =
                    (*src.0.p().cast::<i32>().offset(i as isize)).wrapping_shr((s % 32) as u32);
            }
            m.call_with_3_args::<Ptr<rt::c_void>, Ptr<rt::c_void>, i32, *mut rt::c_void, *mut rt::c_void, i32>(
                src.0.p().cast(),
                dst.0.p().cast(),
                s,
            );
            for i in 0..4i32 {
                check_eq!(
                    *expected.0.p().cast::<i32>().offset(i as isize),
                    *dst.0.p().cast::<i32>().offset(i as isize),
                    c"expected[i] == dst[i]"
                );
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I32x4ShrS_VariableShift".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 263)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 263), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 263), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest>::new_turboshaft_simd_shift_test_simd_shift_i32x4_shr_s_variable_shift_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I32X4_SHR_S_VARIABLE_SHIFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI32x4ShrSVariableShiftTestVtable {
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

/// Tests for i64x2_shr_s (64-bit lane signed right shift)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(63).base; // lane_size - 1 for 64-bit lane
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I64x2ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX - 1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0; 2];
        let mut expected = rt::room!(rt::Align16<[isize; 2]>);
        for i in 0..2i32 {
            *expected.0.p().cast::<isize>().offset(i as isize).m() =
                *src.0.p().cast::<isize>().offset(i as isize) >> 63;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(src.0.p().cast(), dst.0.p().cast());
        for i in 0..2i32 {
            check_eq!(
                *expected.0.p().cast::<isize>().offset(i as isize),
                *dst.0.p().cast::<isize>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I64x2ShrS_ShiftMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 296)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 296), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 296), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_MAX_IMMEDIATE_TEST_VTABLE));
        // Tests for i64x2_shr_s (64-bit lane signed right shift)
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let shift = m.base_assembler.base_reducer_stack.word32_constant_i32(32).base;
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I64x2ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX - 1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0; 2];
        let mut expected = rt::room!(rt::Align16<[isize; 2]>);
        for i in 0..2i32 {
            *expected.0.p().cast::<isize>().offset(i as isize).m() =
                *src.0.p().cast::<isize>().offset(i as isize) >> 32;
        }
        m.call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(src.0.p().cast(), dst.0.p().cast());
        for i in 0..2i32 {
            check_eq!(
                *expected.0.p().cast::<isize>().offset(i as isize),
                *dst.0.p().cast::<isize>().offset(i as isize),
                c"expected[i] == dst[i]"
            );
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_non_max_immediate_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I64x2ShrS_ShiftNonMaxImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 325)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 325), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 325), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest>::new_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_shift_non_max_immediate_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_SHIFT_NON_MAX_IMMEDIATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI64x2ShrSShiftNonMaxImmediateTestVtable {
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
pub struct TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest, base: TestWithIsolateAndZone);

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest {
    pub unsafe fn test_body(&self) {
        if !simd_is_supported() {
            return;
        }
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_3_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Pointer(),
                MachineType::Pointer(),
                MachineType::Int32()
            )
        );
        let src_ptr = m.parameter(0);
        let dst_ptr = m.parameter(1);
        let shift = m.parameter(2);
        let input = m.load(MachineType::Simd128(), src_ptr);
        let result = m
            .base_assembler
            .base_reducer_stack
            .simd128_shift(V::from_op_index(input), V::from_op_index(shift), Simd128ShiftOpKind::I64x2ShrS)
            .base;
        m.store(MachineRepresentation::Simd128, dst_ptr, result, WriteBarrierKind::NoWriteBarrier);
        m.base_assembler.base_reducer_stack.return_(m.base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        let mut src = rt::room!(rt::Align16<[isize; 2]>);
        src.0 = [(-i64::MAX - 1) as isize, isize::MAX];
        let mut dst = rt::room!(rt::Align16<[isize; 2]>);
        dst.0 = [0; 2];
        rt::local!(t, [i32; 7]);
        *t.cast::<i32>().m() = 0;
        *t.cast::<i32>().add(1).m() = 1;
        *t.cast::<i32>().add(2).m() = 32;
        *t.cast::<i32>().add(3).m() = 63;
        *t.cast::<i32>().add(4).m() = 64;
        *t.cast::<i32>().add(5).m() = 65;
        *t.cast::<i32>().add(6).m() = 127;
        let range = initializer_list::<i32>::of(t.raw());
        for s in rt::values(range.begin(), range.end()) {
            let mut expected = rt::room!(rt::Align16<[isize; 2]>);
            for i in 0..2i32 {
                *expected.0.p().cast::<isize>().offset(i as isize).m() =
                    (*src.0.p().cast::<isize>().offset(i as isize)).wrapping_shr((s % 64) as u32);
            }
            m.call_with_3_args::<Ptr<rt::c_void>, Ptr<rt::c_void>, i32, *mut rt::c_void, *mut rt::c_void, i32>(
                src.0.p().cast(),
                dst.0.p().cast(),
                s,
            );
            for i in 0..2i32 {
                check_eq!(
                    *expected.0.p().cast::<isize>().offset(i as isize),
                    *dst.0.p().cast::<isize>().offset(i as isize),
                    c"expected[i] == dst[i]"
                );
            }
        }
    }
}

pub static TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_variable_shift_test_test_info() {
    *TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_VARIABLE_SHIFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSimdShiftTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimdShift_I64x2ShrS_VariableShift".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 354)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 354), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-simd-shift-unittest.cc".p(), 354), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest>(TestFactoryImpl::<TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest>::new_turboshaft_simd_shift_test_simd_shift_i64x2_shr_s_variable_shift_test())).0).release().cast())
    };
}

impl TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SIMD_SHIFT_TEST_SIMD_SHIFT_I64X2_SHR_S_VARIABLE_SHIFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSimdShiftTestSimdShiftI64x2ShrSVariableShiftTestVtable {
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
