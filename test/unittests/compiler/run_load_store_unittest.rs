// Copyright 2016 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/run-load-store-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, CmpEQImpl_void_ptr_void_ptr, V8_Fatal};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::{kSystemPointerSize, kZapValue};
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::base::logging::{
    CmpEQImpl_5af9, CmpEQImpl_isize_isize, CmpEQImpl_u16_u16, CmpEQImpl_u32_u32, CmpEQImpl_u8_u8, CmpNEImpl_i32_i32,
    CmpNEImpl_u16_u16, CmpNEImpl_u32_u32, CmpNEImpl_void_ptr_void_ptr,
};
use crate::src::copies::base::overflowing_math::{AddWithWraparound_i32, MulWithWraparound_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi};
use crate::src::utils::memcopy::MemCopy;
use crate::test_::common::call_tester::{CallHelper_i32, CallHelper_u32, CallHelper_usize};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::shared::copies::src::base::logging::{
    CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref, CmpEQImpl_f32_f32, CmpEQImpl_f64_f64, CmpEQImpl_i32_i16,
    CmpNEImpl_isize_isize,
};
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester_Tagged_HeapObject, BufferedRawMachineAssemblerTester_Tagged_Object,
    BufferedRawMachineAssemblerTester_Tagged_Smi, BufferedRawMachineAssemblerTester_f32,
    BufferedRawMachineAssemblerTester_f64, BufferedRawMachineAssemblerTester_i16,
    BufferedRawMachineAssemblerTester_i32, BufferedRawMachineAssemblerTester_i8,
    BufferedRawMachineAssemblerTester_isize, BufferedRawMachineAssemblerTester_u16,
    BufferedRawMachineAssemblerTester_u32, BufferedRawMachineAssemblerTester_u8,
    BufferedRawMachineAssemblerTester_void_ptr, CheckEq_Tagged_HeapObject, CheckEq_Tagged_Object, CheckEq_Tagged_Smi,
    CheckEq_f32, CheckEq_f64, CheckEq_i16, CheckEq_i32, CheckEq_i8, CheckEq_isize, CheckEq_u16, CheckEq_u32,
    CheckEq_u8, CheckEq_void_ptr, RawMachineAssemblerTester_i32, RawMachineAssemblerTester_u32,
    RawMachineAssemblerTester_usize,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_40df_712_640df, __Cr_make_unique_d783_712_8d783, __Cr_make_unique_f4ed_712_6f4ed,
    __Cr_unique_ptr_0e67_0f84cd8676100e67, __Cr_unique_ptr_6d55_a6d55, make_unique_05b1, make_unique_06de,
    make_unique_07ce, make_unique_2136, make_unique_2437, make_unique_271f, make_unique_451c, make_unique_4732,
    make_unique_6595, make_unique_6c40, make_unique_6de3, make_unique_70ed, make_unique_7144, make_unique_96ef,
    make_unique_9af5, make_unique_b8bd, make_unique_c309, make_unique_c5bb, make_unique_dee4, make_unique_eed3,
    unique_ptr_0a4b, unique_ptr_1128, unique_ptr_17d1, unique_ptr_2d32, unique_ptr_3773, unique_ptr_490a,
    unique_ptr_5670, unique_ptr_5671, unique_ptr_56a9, unique_ptr_5d2e, unique_ptr_6934, unique_ptr_7ede,
    unique_ptr_86b9, unique_ptr_8fa8, unique_ptr_99db, unique_ptr_cd7f, unique_ptr_cfee, unique_ptr_d751,
    unique_ptr_dc0d, unique_ptr_f785, unique_ptr_fb89,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_b471, CmpEQImpl_e87b, CmpEQImpl_i16_i16, CmpEQImpl_i16_i32, CmpEQImpl_i32_i8, CmpEQImpl_i8_i8,
    CmpNEImpl_2ff3, CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref, CmpNEImpl_b115, CmpNEImpl_f32_f32, CmpNEImpl_f64_f64,
    CmpNEImpl_i16_i16, CmpNEImpl_u8_u8, base_CmpEQImpl_i8_i32_i8_i32_424_601d3, base_CmpNEImpl_i8_i8_i8_i8_425_0e18c,
};
use crate::test_::unittests::copies::test_::common::value_helper::FloatCompareWrapper_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_RunLoadStoreTest, SuiteApiResolver_RunLoadStoreTest,
};
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub type TestAlignment = u32;
pub const kAligned: TestAlignment = 0;
pub const kUnaligned: TestAlignment = 1;

pub unsafe fn ComputeOffset(real_address: *mut rt::c_void, offset: i32) -> *mut u8 {
    (real_address as usize).wrapping_sub(offset as usize) as *mut u8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest),
    pub delete: unsafe fn(*mut RunLoadStoreTest),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest),
    pub Setup: unsafe fn(*mut RunLoadStoreTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_VTABLE: rt::Const<(rt::VTable<RunLoadStoreTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_vtable {
        destroy: RunLoadStoreTest::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const RunLoadStoreTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn RunLoadInt32(this: *mut Self, t: TestAlignment) {
        rt::large!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _m = rt::guard(m);
        let mut p1: i32 = 0;
        if t as i32 == kAligned as i32 {
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::LoadFromPointer(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut p1 as *mut rt::c_void,
                    MachineType::Int32(),
                    0,
                ),
            );
        } else if t as i32 == kUnaligned as i32 {
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::UnalignedLoadFromPointer(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut p1 as *mut rt::c_void,
                    MachineType::Int32(),
                    0,
                ),
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            p1 = i;
            let _cmp = CmpEQImpl_i32_i32(p1, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"p1 == m.Call()");
        }
    }

    #[inline]
    pub unsafe fn RunLoadInt32Offset(this: *mut Self, t: TestAlignment) {
        let mut p1: i32 = 0;
        let mut offsets: [i32; 10] = [-2000000, -100, -101, 1, 3, 7, 120, 2000, 2000000000, 0xFF];
        let mut i: usize = 0;
        while i < size_of::<[i8; 10]>() {
            {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let offset = *(&raw mut offsets as *mut i32).add(i);
                let pointer = ComputeOffset(&raw mut p1 as *mut rt::c_void, offset);
                // generate load [#base + #index]
                if t as i32 == kAligned as i32 {
                    RawMachineAssembler::Return(
                        &raw mut (*m).base_RawMachineAssembler,
                        RawMachineAssembler::LoadFromPointer(
                            &raw mut (*m).base_RawMachineAssembler,
                            pointer as *mut rt::c_void,
                            MachineType::Int32(),
                            offset,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    RawMachineAssembler::Return(
                        &raw mut (*m).base_RawMachineAssembler,
                        RawMachineAssembler::UnalignedLoadFromPointer(
                            &raw mut (*m).base_RawMachineAssembler,
                            pointer as *mut rt::c_void,
                            MachineType::Int32(),
                            offset,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                let range_1 = ValueHelper::int32_vector();
                for j in rt::values(range_1.begin(), range_1.end()) {
                    p1 = j;
                    let _cmp = CmpEQImpl_i32_i32(p1, CallHelper_i32::Call(m as *mut CallHelper_i32));
                    rt::check!(_cmp, V8_Fatal, c"p1 == m.Call()");
                }
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn RunLoadStoreFloat32Offset(this: *mut Self, t: TestAlignment) {
        let mut p1: f32 = 0.0;
        let mut p2: f32 = 0.0;
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let magic = AddWithWraparound_i32(0x2342AABB, MulWithWraparound_i32(i, 3));
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let offset = i;
            let from = ComputeOffset(&raw mut p1 as *mut rt::c_void, offset);
            let to = ComputeOffset(&raw mut p2 as *mut rt::c_void, offset);
            // generate load [#base + #index]
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    MachineType::Float32(),
                    RawMachineAssembler::PointerConstant(
                        &raw mut (*m).base_RawMachineAssembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    machine_representation::kFloat32,
                    RawMachineAssembler::PointerConstant(&raw mut (*m).base_RawMachineAssembler, to as *mut rt::c_void),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    MachineType::Float32(),
                    RawMachineAssembler::PointerConstant(
                        &raw mut (*m).base_RawMachineAssembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    machine_representation::kFloat32,
                    RawMachineAssembler::PointerConstant(&raw mut (*m).base_RawMachineAssembler, to as *mut rt::c_void),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                    load,
                );
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, magic),
            );
            let range_2 = ValueHelper::float32_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                p1 = j;
                p2 = j - 5.0;
                let _cmp = CmpEQImpl_i32_i32(magic, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"magic == m.Call()");
                let _cmp =
                    CmpEQImpl_e87b(FloatCompareWrapper_f64::new(p1 as f64), FloatCompareWrapper_f64::new(p2 as f64));
                rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(p1) == DoubleWrapper(p2)");
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStoreFloat64Offset(this: *mut Self, t: TestAlignment) {
        let mut p1: f64 = 0.0;
        let mut p2: f64 = 0.0;
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let magic = AddWithWraparound_i32(0x2342AABB, MulWithWraparound_i32(i, 3));
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let offset = i;
            let from = ComputeOffset(&raw mut p1 as *mut rt::c_void, offset);
            let to = ComputeOffset(&raw mut p2 as *mut rt::c_void, offset);
            // generate load [#base + #index]
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    MachineType::Float64(),
                    RawMachineAssembler::PointerConstant(
                        &raw mut (*m).base_RawMachineAssembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    machine_representation::kFloat64,
                    RawMachineAssembler::PointerConstant(&raw mut (*m).base_RawMachineAssembler, to as *mut rt::c_void),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    MachineType::Float64(),
                    RawMachineAssembler::PointerConstant(
                        &raw mut (*m).base_RawMachineAssembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    machine_representation::kFloat64,
                    RawMachineAssembler::PointerConstant(&raw mut (*m).base_RawMachineAssembler, to as *mut rt::c_void),
                    RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, offset as isize),
                    load,
                );
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, magic),
            );
            let range_2 = ValueHelper::float64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                p1 = j;
                p2 = j - 5.0;
                let _cmp = CmpEQImpl_i32_i32(magic, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"magic == m.Call()");
                let _cmp = CmpEQImpl_e87b(FloatCompareWrapper_f64::new(p1), FloatCompareWrapper_f64::new(p2));
                rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(p1) == DoubleWrapper(p2)");
            }
        }
    }

    // Initializes the buffer with some raw data respecting requested
    // representation of the values.
    #[inline]
    pub unsafe fn InitBuffer_f64(this: *mut Self, buffer: *mut f64, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<f64>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_f32(this: *mut Self, buffer: *mut f32, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<f32>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_i32(this: *mut Self, buffer: *mut i32, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<i32>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_isize(this: *mut Self, buffer: *mut isize, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<isize>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_i16(this: *mut Self, buffer: *mut i16, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<i16>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_i8(this: *mut Self, buffer: *mut i8, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<i8>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_u8(this: *mut Self, buffer: *mut u8, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<u8>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_u32(this: *mut Self, buffer: *mut u32, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<u32>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_u16(this: *mut Self, buffer: *mut u16, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<u16>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_Tagged_HeapObject(
        this: *mut Self,
        buffer: *mut Tagged_HeapObject,
        length: usize,
        type_: MachineType,
    ) {
        let kBufferSize: usize = size_of::<Tagged_HeapObject>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_Tagged_Object(
        this: *mut Self,
        buffer: *mut Tagged_Object,
        length: usize,
        type_: MachineType,
    ) {
        let kBufferSize: usize = size_of::<Tagged_Object>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_Tagged_Smi(this: *mut Self, buffer: *mut Tagged_Smi, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<Tagged_Smi>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view: *mut Tagged_Smi = buffer.add(0);
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn InitBuffer_void_ptr(
        this: *mut Self,
        buffer: *mut *mut rt::c_void,
        length: usize,
        type_: MachineType,
    ) {
        let kBufferSize: usize = size_of::<*mut rt::c_void>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..kBufferSize {
                *raw.add(i) = (i.wrapping_add(kBufferSize) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let smi_view = buffer.add(0) as *mut Tagged_Smi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                kBufferSize,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking AnyTagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::FromInt(i.wrapping_add(kBufferSize) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_f64(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [f64; 16]);
        Self::InitBuffer_f64(this, buffer as *mut f64, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_f64);
                BufferedRawMachineAssemblerTester_f64::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<f64>() as i32),
                ) as *mut f64;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<f64>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_f64::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_f64::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_f64(*(buffer as *mut f64).offset(i as isize), BufferedRawMachineAssemblerTester_f64::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_f32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [f32; 16]);
        Self::InitBuffer_f32(this, buffer as *mut f32, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_f32);
                BufferedRawMachineAssemblerTester_f32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<f32>() as i32),
                ) as *mut f32;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<f32>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_f32::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_f32::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_f32(*(buffer as *mut f32).offset(i as isize), BufferedRawMachineAssemblerTester_f32::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_i32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [i32; 16]);
        Self::InitBuffer_i32(this, buffer as *mut i32, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_i32);
                BufferedRawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<i32>() as i32),
                ) as *mut i32;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<i32>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_i32::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_i32::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_i32(*(buffer as *mut i32).offset(i as isize), BufferedRawMachineAssemblerTester_i32::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_isize(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [isize; 16]);
        Self::InitBuffer_isize(this, buffer as *mut isize, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_isize);
                BufferedRawMachineAssemblerTester_isize::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<isize>() as i32),
                ) as *mut isize;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<isize>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_isize::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_isize::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_isize(
                    *(buffer as *mut isize).offset(i as isize),
                    BufferedRawMachineAssemblerTester_isize::Call(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_i16(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [i16; 16]);
        Self::InitBuffer_i16(this, buffer as *mut i16, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_i16);
                BufferedRawMachineAssemblerTester_i16::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<i16>() as i32),
                ) as *mut i16;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<i16>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_i16::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_i16::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_i16(*(buffer as *mut i16).offset(i as isize), BufferedRawMachineAssemblerTester_i16::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_i8(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [i8; 16]);
        Self::InitBuffer_i8(this, buffer as *mut i8, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_i8);
                BufferedRawMachineAssemblerTester_i8::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<i8>() as i32),
                ) as *mut i8;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<i8>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_i8::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_i8::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_i8(*(buffer as *mut i8).offset(i as isize), BufferedRawMachineAssemblerTester_i8::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_u8(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [u8; 16]);
        Self::InitBuffer_u8(this, buffer as *mut u8, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_u8);
                BufferedRawMachineAssemblerTester_u8::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<u8>() as i32),
                );
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<u8>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_u8::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_u8::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_u8(*(buffer as *mut u8).offset(i as isize), BufferedRawMachineAssemblerTester_u8::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_u32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [u32; 16]);
        Self::InitBuffer_u32(this, buffer as *mut u32, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_u32);
                BufferedRawMachineAssemblerTester_u32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<u32>() as i32),
                ) as *mut u32;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<u32>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_u32::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_u32::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_u32(*(buffer as *mut u32).offset(i as isize), BufferedRawMachineAssemblerTester_u32::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_u16(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [u16; 16]);
        Self::InitBuffer_u16(this, buffer as *mut u16, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_u16);
                BufferedRawMachineAssemblerTester_u16::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<u16>() as i32),
                ) as *mut u16;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<u16>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_u16::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_u16::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_u16(*(buffer as *mut u16).offset(i as isize), BufferedRawMachineAssemblerTester_u16::Call(m));
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_Tagged_HeapObject(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        let mut buffer: [Tagged_HeapObject; 16] = {
            rt::large!(v_1, [Tagged_HeapObject; 16]);
            rt::construct_array(v_1 as *mut Tagged_HeapObject, 16usize, |e_2| *e_2 = Tagged_HeapObject::new());
            *v_1
        };
        Self::InitBuffer_Tagged_HeapObject(this, &raw mut buffer as *mut Tagged_HeapObject, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_Tagged_HeapObject);
                BufferedRawMachineAssemblerTester_Tagged_HeapObject::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut buffer[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<Tagged_HeapObject>() as i32),
                ) as *mut Tagged_HeapObject;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<Tagged_HeapObject>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_Tagged_HeapObject::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_Tagged_HeapObject::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_Tagged_HeapObject(
                    *(&raw mut buffer as *mut Tagged_HeapObject).offset(i as isize),
                    BufferedRawMachineAssemblerTester_Tagged_HeapObject::Call(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_Tagged_Object(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        let mut buffer: [Tagged_Object; 16] = {
            rt::large!(v_1, [Tagged_Object; 16]);
            rt::construct_array(v_1 as *mut Tagged_Object, 16usize, |e_2| *e_2 = Tagged_Object::new());
            *v_1
        };
        Self::InitBuffer_Tagged_Object(this, &raw mut buffer as *mut Tagged_Object, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_Tagged_Object);
                BufferedRawMachineAssemblerTester_Tagged_Object::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut buffer[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<Tagged_Object>() as i32),
                ) as *mut Tagged_Object;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<Tagged_Object>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_Tagged_Object::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_Tagged_Object::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_Tagged_Object(
                    *(&raw mut buffer as *mut Tagged_Object).offset(i as isize),
                    BufferedRawMachineAssemblerTester_Tagged_Object::Call(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_Tagged_Smi(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        let mut buffer: [Tagged_Smi; 16] = {
            rt::large!(v_1, [Tagged_Smi; 16]);
            rt::construct_array(v_1 as *mut Tagged_Smi, 16usize, |e_2| *e_2 = Tagged_Smi::new());
            *v_1
        };
        Self::InitBuffer_Tagged_Smi(this, &raw mut buffer as *mut Tagged_Smi, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_Tagged_Smi);
                BufferedRawMachineAssemblerTester_Tagged_Smi::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut buffer[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<Tagged_Smi>() as i32),
                ) as *mut Tagged_Smi;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<Tagged_Smi>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_Tagged_Smi::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_Tagged_Smi::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_Tagged_Smi(
                    *(&raw mut buffer as *mut Tagged_Smi).offset(i as isize),
                    BufferedRawMachineAssemblerTester_Tagged_Smi::Call(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadImmIndex_void_ptr(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(buffer, [*mut rt::c_void; 16]);
        Self::InitBuffer_void_ptr(this, buffer as *mut *mut rt::c_void, kNumElems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..kNumElems {
                rt::large!(m, BufferedRawMachineAssemblerTester_void_ptr);
                BufferedRawMachineAssemblerTester_void_ptr::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let mut base_pointer = ComputeOffset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<*mut rt::c_void>() as i32),
                ) as *mut *mut rt::c_void;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::Int32Constant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    offset.wrapping_add(i).wrapping_mul(size_of::<*mut rt::c_void>() as i32),
                );
                if t as i32 == kAligned as i32 {
                    BufferedRawMachineAssemblerTester_void_ptr::Return(
                        m,
                        RawMachineAssembler::Load_Node_ptr(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if t as i32 == kUnaligned as i32 {
                    BufferedRawMachineAssemblerTester_void_ptr::Return(
                        m,
                        RawMachineAssembler::UnalignedLoad(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                CheckEq_void_ptr(
                    *(buffer as *mut *mut rt::c_void).offset(i as isize),
                    BufferedRawMachineAssemblerTester_void_ptr::Call(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_f64(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [f64; 16]);
        rt::large!(out_buffer, [f64; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = 0.0f64;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        Self::InitBuffer_f64(this, in_buffer as *mut f64, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<f64>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<f64>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut f64).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_f64_f64(
                *(in_buffer as *mut f64).offset(x as isize),
                *(out_buffer as *mut f64).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_f64(*(in_buffer as *mut f64).offset(x as isize), *(out_buffer as *mut f64).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_f64_f64(zap_value, *(out_buffer as *mut f64).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_f32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [f32; 16]);
        rt::large!(out_buffer, [f32; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = 0.0f32;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        Self::InitBuffer_f32(this, in_buffer as *mut f32, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<f32>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<f32>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut f32).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_f32_f32(
                *(in_buffer as *mut f32).offset(x as isize),
                *(out_buffer as *mut f32).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_f32(*(in_buffer as *mut f32).offset(x as isize), *(out_buffer as *mut f32).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_f32_f32(zap_value, *(out_buffer as *mut f32).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_i32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [i32; 16]);
        rt::large!(out_buffer, [i32; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value: i32 = 0;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        Self::InitBuffer_i32(this, in_buffer as *mut i32, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<i32>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<i32>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut i32).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_i32_i32(
                *(in_buffer as *mut i32).offset(x as isize),
                *(out_buffer as *mut i32).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_i32(*(in_buffer as *mut i32).offset(x as isize), *(out_buffer as *mut i32).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_i32_i32(zap_value, *(out_buffer as *mut i32).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_isize(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [isize; 16]);
        rt::large!(out_buffer, [isize; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value: isize = 0;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        Self::InitBuffer_isize(this, in_buffer as *mut isize, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<isize>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<isize>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut isize).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_isize_isize(
                *(in_buffer as *mut isize).offset(x as isize),
                *(out_buffer as *mut isize).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_isize(
                *(in_buffer as *mut isize).offset(x as isize),
                *(out_buffer as *mut isize).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_isize_isize(zap_value, *(out_buffer as *mut isize).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_i16(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [i16; 16]);
        rt::large!(out_buffer, [i16; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value: i16 = 0;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i16>());
        Self::InitBuffer_i16(this, in_buffer as *mut i16, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<i16>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<i16>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut i16).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_i16_i16(
                *(in_buffer as *mut i16).offset(x as isize),
                *(out_buffer as *mut i16).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_i16(*(in_buffer as *mut i16).offset(x as isize), *(out_buffer as *mut i16).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_i16_i16(zap_value, *(out_buffer as *mut i16).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_i8(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [i8; 16]);
        rt::large!(out_buffer, [i8; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value: i8 = 0;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i8>());
        Self::InitBuffer_i8(this, in_buffer as *mut i8, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<i8>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<i8>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut i8).offset(z as isize) = zap_value;
            }
            let _cmp = base_CmpNEImpl_i8_i8_i8_i8_425_0e18c(
                *(in_buffer as *mut i8).offset(x as isize),
                *(out_buffer as *mut i8).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_i8(*(in_buffer as *mut i8).offset(x as isize), *(out_buffer as *mut i8).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_i8_i8(zap_value, *(out_buffer as *mut i8).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_u8(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [u8; 16]);
        rt::large!(out_buffer, [u8; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value: u8 = 0;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u8>());
        Self::InitBuffer_u8(this, in_buffer as *mut u8, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<u8>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<u8>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut u8).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_u8_u8(
                *(in_buffer as *mut u8).offset(x as isize),
                *(out_buffer as *mut u8).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_u8(*(in_buffer as *mut u8).offset(x as isize), *(out_buffer as *mut u8).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_u8_u8(zap_value, *(out_buffer as *mut u8).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_u32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [u32; 16]);
        rt::large!(out_buffer, [u32; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value: u32 = 0;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        Self::InitBuffer_u32(this, in_buffer as *mut u32, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<u32>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<u32>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut u32).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_u32_u32(
                *(in_buffer as *mut u32).offset(x as isize),
                *(out_buffer as *mut u32).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_u32(*(in_buffer as *mut u32).offset(x as isize), *(out_buffer as *mut u32).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_u32_u32(zap_value, *(out_buffer as *mut u32).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_u16(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [u16; 16]);
        rt::large!(out_buffer, [u16; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value: u16 = 0;
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u16>());
        Self::InitBuffer_u16(this, in_buffer as *mut u16, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<u16>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<u16>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut u16).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_u16_u16(
                *(in_buffer as *mut u16).offset(x as isize),
                *(out_buffer as *mut u16).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_u16(*(in_buffer as *mut u16).offset(x as isize), *(out_buffer as *mut u16).offset(y as isize));
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_u16_u16(zap_value, *(out_buffer as *mut u16).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_Tagged_HeapObject(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        let mut in_buffer: [Tagged_HeapObject; 16] = {
            rt::large!(v_1, [Tagged_HeapObject; 16]);
            rt::construct_array(v_1 as *mut Tagged_HeapObject, 16usize, |e_2| *e_2 = Tagged_HeapObject::new());
            *v_1
        };
        let mut out_buffer: [Tagged_HeapObject; 16] = {
            rt::large!(v_3, [Tagged_HeapObject; 16]);
            rt::construct_array(v_3 as *mut Tagged_HeapObject, 16usize, |e_4| *e_4 = Tagged_HeapObject::new());
            *v_3
        };
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = Tagged_HeapObject::new();
        MemCopy(
            &raw mut zap_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<Tagged_HeapObject>(),
        );
        Self::InitBuffer_Tagged_HeapObject(
            this,
            &raw mut in_buffer as *mut Tagged_HeapObject,
            kNumElems as usize,
            type_,
        );
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<Tagged_HeapObject>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<Tagged_HeapObject>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(&raw mut out_buffer as *mut Tagged_HeapObject).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_b115(
                *(&raw mut in_buffer as *mut Tagged_HeapObject).offset(x as isize),
                *(&raw mut out_buffer as *mut Tagged_HeapObject).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_Tagged_HeapObject(
                *(&raw mut in_buffer as *mut Tagged_HeapObject).offset(x as isize),
                *(&raw mut out_buffer as *mut Tagged_HeapObject).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp =
                        CmpEQImpl_b471(zap_value, *(&raw mut out_buffer as *mut Tagged_HeapObject).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_Tagged_Object(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        let mut in_buffer: [Tagged_Object; 16] = {
            rt::large!(v_1, [Tagged_Object; 16]);
            rt::construct_array(v_1 as *mut Tagged_Object, 16usize, |e_2| *e_2 = Tagged_Object::new());
            *v_1
        };
        let mut out_buffer: [Tagged_Object; 16] = {
            rt::large!(v_3, [Tagged_Object; 16]);
            rt::construct_array(v_3 as *mut Tagged_Object, 16usize, |e_4| *e_4 = Tagged_Object::new());
            *v_3
        };
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = Tagged_Object::new();
        MemCopy(
            &raw mut zap_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<Tagged_Object>(),
        );
        Self::InitBuffer_Tagged_Object(this, &raw mut in_buffer as *mut Tagged_Object, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<Tagged_Object>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<Tagged_Object>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(&raw mut out_buffer as *mut Tagged_Object).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_2ff3(
                *(&raw mut in_buffer as *mut Tagged_Object).offset(x as isize),
                *(&raw mut out_buffer as *mut Tagged_Object).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_Tagged_Object(
                *(&raw mut in_buffer as *mut Tagged_Object).offset(x as isize),
                *(&raw mut out_buffer as *mut Tagged_Object).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp =
                        CmpEQImpl_5af9(zap_value, *(&raw mut out_buffer as *mut Tagged_Object).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_Tagged_Smi(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        let mut in_buffer: [Tagged_Smi; 16] = {
            rt::large!(v_1, [Tagged_Smi; 16]);
            rt::construct_array(v_1 as *mut Tagged_Smi, 16usize, |e_2| *e_2 = Tagged_Smi::new());
            *v_1
        };
        let mut out_buffer: [Tagged_Smi; 16] = {
            rt::large!(v_3, [Tagged_Smi; 16]);
            rt::construct_array(v_3 as *mut Tagged_Smi, 16usize, |e_4| *e_4 = Tagged_Smi::new());
            *v_3
        };
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = Tagged_Smi::new();
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<Tagged_Smi>());
        Self::InitBuffer_Tagged_Smi(this, &raw mut in_buffer as *mut Tagged_Smi, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<Tagged_Smi>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<Tagged_Smi>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(&raw mut out_buffer as *mut Tagged_Smi).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
                *(&raw mut in_buffer as *mut Tagged_Smi).offset(x as isize),
                *(&raw mut out_buffer as *mut Tagged_Smi).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_Tagged_Smi(
                *(&raw mut in_buffer as *mut Tagged_Smi).offset(x as isize),
                *(&raw mut out_buffer as *mut Tagged_Smi).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
                        zap_value,
                        *(&raw mut out_buffer as *mut Tagged_Smi).offset(z as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStore_void_ptr(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let kNumElems: i32 = 16;
        rt::large!(in_buffer, [*mut rt::c_void; 16]);
        rt::large!(out_buffer, [*mut rt::c_void; 16]);
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = std::ptr::null_mut::<rt::c_void>();
        MemCopy(
            &raw mut zap_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<*mut rt::c_void>(),
        );
        Self::InitBuffer_void_ptr(this, in_buffer as *mut *mut rt::c_void, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y: i32 = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::large!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let OK: i32 = 0x29000i32.wrapping_add(x);
            let in_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (x as usize).wrapping_mul(size_of::<*mut rt::c_void>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<*mut rt::c_void>()).wrapping_add(offset as usize) as isize,
            );
            if t as i32 == kAligned as i32 {
                let load = RawMachineAssembler::Load_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::Store_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    kNoWriteBarrier,
                );
            } else if t as i32 == kUnaligned as i32 {
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut *mut rt::c_void).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_void_ptr_void_ptr(
                *(in_buffer as *mut *mut rt::c_void).offset(x as isize),
                *(out_buffer as *mut *mut rt::c_void).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_void_ptr(
                *(in_buffer as *mut *mut rt::c_void).offset(x as isize),
                *(out_buffer as *mut *mut rt::c_void).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_void_ptr_void_ptr(
                        zap_value,
                        *(out_buffer as *mut *mut rt::c_void).offset(z as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_f64(this: *mut Self, type_: MachineType) {
        let mut in_ = 0.0f64;
        let mut out = 0.0f64;
        rt::large!(in_buffer, [u8; 16]);
        rt::large!(out_buffer, [u8; 16]);
        Self::InitBuffer_f64(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<f64>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<f64>(),
            );
            for y in 0..size_of::<f64>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<f64>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_f64(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_f32(this: *mut Self, type_: MachineType) {
        let mut in_ = 0.0f32;
        let mut out = 0.0f32;
        rt::large!(in_buffer, [u8; 8]);
        rt::large!(out_buffer, [u8; 8]);
        Self::InitBuffer_f32(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<f32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<f32>(),
            );
            for y in 0..size_of::<f32>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<f32>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_f32(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_i32(this: *mut Self, type_: MachineType) {
        let mut in_: i32 = 0;
        let mut out: i32 = 0;
        rt::large!(in_buffer, [u8; 8]);
        rt::large!(out_buffer, [u8; 8]);
        Self::InitBuffer_i32(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<i32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<i32>(),
            );
            for y in 0..size_of::<i32>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<i32>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_i32(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_isize(this: *mut Self, type_: MachineType) {
        let mut in_: isize = 0;
        let mut out: isize = 0;
        rt::large!(in_buffer, [u8; 16]);
        rt::large!(out_buffer, [u8; 16]);
        Self::InitBuffer_isize(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<isize>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<isize>(),
            );
            for y in 0..size_of::<isize>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<isize>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_isize(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_i16(this: *mut Self, type_: MachineType) {
        let mut in_: i16 = 0;
        let mut out: i16 = 0;
        let mut in_buffer = rt::room!([u8; 4]);
        let mut out_buffer = rt::room!([u8; 4]);
        Self::InitBuffer_i16(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<i16>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (&raw mut in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<i16>(),
            );
            for y in 0..size_of::<i16>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (&raw mut out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<i16>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_i16(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_u32(this: *mut Self, type_: MachineType) {
        let mut in_: u32 = 0;
        let mut out: u32 = 0;
        rt::large!(in_buffer, [u8; 8]);
        rt::large!(out_buffer, [u8; 8]);
        Self::InitBuffer_u32(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<u32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<u32>(),
            );
            for y in 0..size_of::<u32>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<u32>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_u32(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_u16(this: *mut Self, type_: MachineType) {
        let mut in_: u16 = 0;
        let mut out: u16 = 0;
        let mut in_buffer = rt::room!([u8; 4]);
        let mut out_buffer = rt::room!([u8; 4]);
        Self::InitBuffer_u16(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<u16>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (&raw mut in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<u16>(),
            );
            for y in 0..size_of::<u16>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    &raw mut out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (&raw mut out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<u16>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_u16(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunUnalignedLoadStoreUnalignedAccess_void_ptr(this: *mut Self, type_: MachineType) {
        let mut in_ = std::ptr::null_mut::<rt::c_void>();
        let mut out = std::ptr::null_mut::<rt::c_void>();
        rt::large!(in_buffer, [u8; 16]);
        rt::large!(out_buffer, [u8; 16]);
        Self::InitBuffer_void_ptr(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<*mut rt::c_void>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use MemCopy() to handle that.
            MemCopy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<*mut rt::c_void>(),
            );
            for y in 0..size_of::<*mut rt::c_void>() as i32 {
                rt::large!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
                let _m = rt::guard(m);
                let OK: i32 = 0x29000i32.wrapping_add(x);
                let in_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, x as isize);
                let load = RawMachineAssembler::UnalignedLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base_RawMachineAssembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, y as isize);
                RawMachineAssembler::UnalignedStore_Node_ptr(
                    &raw mut (*m).base_RawMachineAssembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
                );
                let _cmp = CmpEQImpl_i32_i32(OK, CallHelper_i32::Call(m as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use MemCopy() to handle that.
                MemCopy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<*mut rt::c_void>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                CheckEq_void_ptr(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn RunLoadStoreSignExtend32(this: *mut Self, t: TestAlignment) {
        let mut buffer = rt::room!([i32; 4]);
        rt::large!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _m = rt::guard(m);
        let load8 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*m).base_RawMachineAssembler,
            &raw mut buffer[0] as *mut rt::c_void,
            MachineType::Int8(),
            0,
        );
        if t as i32 == kAligned as i32 {
            let load16 = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int16(),
                0,
            );
            let load32 = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int32(),
                0,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[1] as *mut rt::c_void,
                machine_representation::kWord32,
                load8,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[2] as *mut rt::c_void,
                machine_representation::kWord32,
                load16,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[3] as *mut rt::c_void,
                machine_representation::kWord32,
                load32,
            );
        } else if t as i32 == kUnaligned as i32 {
            let load16 = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int16(),
                0,
            );
            let load32 = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int32(),
                0,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[1] as *mut rt::c_void,
                machine_representation::kWord32,
                load8,
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[2] as *mut rt::c_void,
                machine_representation::kWord32,
                load16,
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[3] as *mut rt::c_void,
                machine_representation::kWord32,
                load32,
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, load8);
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            buffer[0] = i;
            let _cmp = base_CmpEQImpl_i8_i32_i8_i32_424_601d3(
                (i & 0xFF) as i8,
                CallHelper_i32::Call(m as *mut CallHelper_i32),
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int8_t>(i & 0xFF) == m.Call()");
            let _cmp = base_CmpEQImpl_i8_i32_i8_i32_424_601d3((i & 0xFF) as i8, buffer[1]);
            rt::check!(_cmp, V8_Fatal, c"static_cast<int8_t>(i & 0xFF) == buffer[1]");
            let _cmp = CmpEQImpl_i16_i32((i & 0xFFFF) as i16, buffer[2]);
            rt::check!(_cmp, V8_Fatal, c"static_cast<int16_t>(i & 0xFFFF) == buffer[2]");
            let _cmp = CmpEQImpl_i32_i32(i, buffer[3]);
            rt::check!(_cmp, V8_Fatal, c"i == buffer[3]");
        }
    }

    #[inline]
    pub unsafe fn RunLoadStoreZeroExtend32(this: *mut Self, t: TestAlignment) {
        let mut buffer = rt::room!([u32; 4]);
        rt::large!(m, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _m = rt::guard(m);
        let load8 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*m).base_RawMachineAssembler,
            &raw mut buffer[0] as *mut rt::c_void,
            MachineType::Uint8(),
            0,
        );
        if t as i32 == kAligned as i32 {
            let load16 = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[1] as *mut rt::c_void,
                machine_representation::kWord32,
                load8,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[2] as *mut rt::c_void,
                machine_representation::kWord32,
                load16,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[3] as *mut rt::c_void,
                machine_representation::kWord32,
                load32,
            );
        } else if t as i32 == kUnaligned as i32 {
            let load16 = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[1] as *mut rt::c_void,
                machine_representation::kWord32,
                load8,
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[2] as *mut rt::c_void,
                machine_representation::kWord32,
                load16,
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[3] as *mut rt::c_void,
                machine_representation::kWord32,
                load32,
            );
        }
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, load8);
        let range_1 = ValueHelper::uint32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            buffer[0] = i;
            let _cmp = CmpEQImpl_u32_u32(i & 0xFF, CallHelper_u32::Call(m as *mut CallHelper_u32));
            rt::check!(_cmp, V8_Fatal, c"(i & 0xFF) == m.Call()");
            let _cmp = CmpEQImpl_u32_u32(i & 0xFF, buffer[1]);
            rt::check!(_cmp, V8_Fatal, c"(i & 0xFF) == buffer[1]");
            let _cmp = CmpEQImpl_u32_u32(i & 0xFFFF, buffer[2]);
            rt::check!(_cmp, V8_Fatal, c"(i & 0xFFFF) == buffer[2]");
            let _cmp = CmpEQImpl_u32_u32(i, buffer[3]);
            rt::check!(_cmp, V8_Fatal, c"i == buffer[3]");
        }
    }

    #[inline]
    pub unsafe fn RunLoadStoreSignExtend64(this: *mut Self, t: TestAlignment) {}

    #[inline]
    pub unsafe fn RunLoadStoreZeroExtend64(this: *mut Self, t: TestAlignment) {
        if kSystemPointerSize < 8 {
            return;
        }
        rt::large!(buffer, [usize; 5]);
        rt::large!(m, RawMachineAssemblerTester_usize);
        RawMachineAssemblerTester_usize::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _m = rt::guard(m);
        let load8 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*m).base_RawMachineAssembler,
            &raw mut (*buffer)[0] as *mut rt::c_void,
            MachineType::Uint8(),
            0,
        );
        if t as i32 == kAligned as i32 {
            let load16 = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            let load64 = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint64(),
                0,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[1] as *mut rt::c_void,
                machine_representation::kWord64,
                load8,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[2] as *mut rt::c_void,
                machine_representation::kWord64,
                load16,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[3] as *mut rt::c_void,
                machine_representation::kWord64,
                load32,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[4] as *mut rt::c_void,
                machine_representation::kWord64,
                load64,
            );
        } else if t as i32 == kUnaligned as i32 {
            let load16 = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            let load64 = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint64(),
                0,
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[1] as *mut rt::c_void,
                machine_representation::kWord64,
                load8,
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[2] as *mut rt::c_void,
                machine_representation::kWord64,
                load16,
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[3] as *mut rt::c_void,
                machine_representation::kWord64,
                load32,
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut (*buffer)[4] as *mut rt::c_void,
                machine_representation::kWord64,
                load64,
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, load8);
        let range_1 = ValueHelper::uint64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            (*buffer)[0] = i;
            let _cmp = CmpEQImpl_usize_usize(i & 0xFF, CallHelper_usize::Call(m as *mut CallHelper_usize));
            rt::check!(_cmp, V8_Fatal, c"(i & 0xFF) == m.Call()");
            let _cmp = CmpEQImpl_usize_usize(i & 0xFF, (*buffer)[1]);
            rt::check!(_cmp, V8_Fatal, c"(i & 0xFF) == buffer[1]");
            let _cmp = CmpEQImpl_usize_usize(i & 0xFFFF, (*buffer)[2]);
            rt::check!(_cmp, V8_Fatal, c"(i & 0xFFFF) == buffer[2]");
            let _cmp = CmpEQImpl_usize_usize(i & 0xFFFFFFFF, (*buffer)[3]);
            rt::check!(_cmp, V8_Fatal, c"(i & 0xFFFFFFFF) == buffer[3]");
            let _cmp = CmpEQImpl_usize_usize(i, (*buffer)[4]);
            rt::check!(_cmp, V8_Fatal, c"i == buffer[4]");
        }
    }

    #[inline]
    pub unsafe fn LoadStoreTruncation_i16(this: *mut Self, kRepresentation: MachineType, t: TestAlignment) {
        let mut input: i16 = 0;
        rt::large!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _m = rt::guard(m);
        let mut ap1 = std::ptr::null_mut::<Node>();
        if t as i32 == kAligned as i32 {
            let a = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation,
                0,
            );
            ap1 = RawMachineAssembler::Int32Add(
                &raw mut (*m).base_RawMachineAssembler,
                a,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 1),
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation.representation(),
                ap1,
            );
        } else if t as i32 == kUnaligned as i32 {
            let a = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation,
                0,
            );
            ap1 = RawMachineAssembler::Int32Add(
                &raw mut (*m).base_RawMachineAssembler,
                a,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 1),
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation.representation(),
                ap1,
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, ap1);
        let max: i16 = i16::MAX;
        let min: i16 = i16::MIN;
        // Test upper bound.
        input = max;
        let _cmp = CmpEQImpl_i32_i32((max as i32).wrapping_add(1), CallHelper_i32::Call(m as *mut CallHelper_i32));
        rt::check!(_cmp, V8_Fatal, c"max + 1 == m.Call()");
        let _cmp = CmpEQImpl_i16_i16(min, input);
        rt::check!(_cmp, V8_Fatal, c"min == input");
        // Test lower bound.
        input = min;
        let _cmp = CmpEQImpl_i16_i32(max.wrapping_add(2), CallHelper_i32::Call(m as *mut CallHelper_i32));
        rt::check!(_cmp, V8_Fatal, c"static_cast<IntType>(max + 2) == m.Call()");
        let _cmp = CmpEQImpl_i32_i16((min as i32).wrapping_add(1), input);
        rt::check!(_cmp, V8_Fatal, c"min + 1 == input");
        // Test all one byte values that are not one byte bounds.
        for i in -127..127i32 {
            input = i as i16;
            let expected: i32 = if i >= 0 {
                i.wrapping_add(1)
            } else {
                (max as i32).wrapping_add(i.wrapping_sub(min as i32)).wrapping_add(2)
            };
            let _cmp = CmpEQImpl_i16_i32(expected as i16, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"static_cast<IntType>(expected) == m.Call()");
            let _cmp = CmpEQImpl_i16_i16(i.wrapping_add(1) as i16, input);
            rt::check!(_cmp, V8_Fatal, c"static_cast<IntType>(i + 1) == input");
        }
    }

    #[inline]
    pub unsafe fn LoadStoreTruncation_i8(this: *mut Self, kRepresentation: MachineType, t: TestAlignment) {
        let mut input: i8 = 0;
        rt::large!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _m = rt::guard(m);
        let mut ap1 = std::ptr::null_mut::<Node>();
        if t as i32 == kAligned as i32 {
            let a = RawMachineAssembler::LoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation,
                0,
            );
            ap1 = RawMachineAssembler::Int32Add(
                &raw mut (*m).base_RawMachineAssembler,
                a,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 1),
            );
            RawMachineAssembler::StoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation.representation(),
                ap1,
            );
        } else if t as i32 == kUnaligned as i32 {
            let a = RawMachineAssembler::UnalignedLoadFromPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation,
                0,
            );
            ap1 = RawMachineAssembler::Int32Add(
                &raw mut (*m).base_RawMachineAssembler,
                a,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 1),
            );
            RawMachineAssembler::UnalignedStoreToPointer(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut input as *mut rt::c_void,
                kRepresentation.representation(),
                ap1,
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, ap1);
        let max: i8 = i8::MAX;
        let min: i8 = i8::MIN;
        // Test upper bound.
        input = max;
        let _cmp = CmpEQImpl_i32_i32((max as i32).wrapping_add(1), CallHelper_i32::Call(m as *mut CallHelper_i32));
        rt::check!(_cmp, V8_Fatal, c"max + 1 == m.Call()");
        let _cmp = CmpEQImpl_i8_i8(min, input);
        rt::check!(_cmp, V8_Fatal, c"min == input");
        // Test lower bound.
        input = min;
        let _cmp =
            base_CmpEQImpl_i8_i32_i8_i32_424_601d3(max.wrapping_add(2), CallHelper_i32::Call(m as *mut CallHelper_i32));
        rt::check!(_cmp, V8_Fatal, c"static_cast<IntType>(max + 2) == m.Call()");
        let _cmp = CmpEQImpl_i32_i8((min as i32).wrapping_add(1), input);
        rt::check!(_cmp, V8_Fatal, c"min + 1 == input");
        // Test all one byte values that are not one byte bounds.
        for i in -127..127i32 {
            input = i as i8;
            let expected: i32 = if i >= 0 {
                i.wrapping_add(1)
            } else {
                (max as i32).wrapping_add(i.wrapping_sub(min as i32)).wrapping_add(2)
            };
            let _cmp =
                base_CmpEQImpl_i8_i32_i8_i32_424_601d3(expected as i8, CallHelper_i32::Call(m as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"static_cast<IntType>(expected) == m.Call()");
            let _cmp = CmpEQImpl_i8_i8(i.wrapping_add(1) as i8, input);
            rt::check!(_cmp, V8_Fatal, c"static_cast<IntType>(i + 1) == input");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadInt32_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32_Test),
    pub Setup: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadInt32_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadInt32_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunLoadStoreTest::RunLoadInt32(this as *mut RunLoadStoreTest, kAligned); }
}

pub static RunLoadStoreTest_RunLoadInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadInt32_Test_test_info_() {
    *RunLoadStoreTest_RunLoadInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d32);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                540,
            ),
            unique_ptr_2d32::release({
                *t_4.p() = __Cr_make_unique_f4ed_712_6f4ed();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadInt32_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32_Test),
    pub Setup: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadInt32_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadInt32_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadInt32(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadInt32_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8fa8);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                544,
            ),
            unique_ptr_8fa8::release({
                *t_4.p() = make_unique_6595();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadInt32Offset_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadInt32Offset_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32Offset_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32Offset_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32Offset_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32Offset_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32Offset_Test),
    pub Setup: unsafe fn(*mut RunLoadStoreTest_RunLoadInt32Offset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadInt32Offset_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadInt32Offset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadInt32Offset_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadInt32Offset_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadInt32Offset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadInt32Offset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadInt32Offset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadInt32Offset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadInt32Offset(this as *mut RunLoadStoreTest, kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadInt32Offset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadInt32Offset_Test_test_info_() {
    *RunLoadStoreTest_RunLoadInt32Offset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0e67_0f84cd8676100e67);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadInt32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                548,
            ),
            __Cr_unique_ptr_0e67_0f84cd8676100e67::release({
                *t_4.p() = make_unique_451c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadInt32Offset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadInt32Offset(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ede);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadInt32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    552,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                552,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                552,
            ),
            unique_ptr_7ede::release({
                *t_4.p() = make_unique_7144();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadInt32Offset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreFloat32Offset_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat32Offset_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat32Offset_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat32Offset_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat32Offset_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat32Offset_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat32Offset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStoreFloat32Offset_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStoreFloat32Offset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStoreFloat32Offset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStoreFloat32Offset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreFloat32Offset(this as *mut RunLoadStoreTest, kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStoreFloat32Offset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6934);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStoreFloat32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_6934::release({
                *t_4.p() = make_unique_271f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStoreFloat32Offset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreFloat32Offset(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_490a);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreFloat32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                560,
            ),
            unique_ptr_490a::release({
                *t_4.p() = __Cr_make_unique_40df_712_640df();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreFloat32Offset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreFloat64Offset_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat64Offset_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat64Offset_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat64Offset_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat64Offset_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat64Offset_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunLoadStoreFloat64Offset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStoreFloat64Offset_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStoreFloat64Offset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStoreFloat64Offset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStoreFloat64Offset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreFloat64Offset(this as *mut RunLoadStoreTest, kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStoreFloat64Offset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17d1);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStoreFloat64Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    564,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                564,
            ),
            unique_ptr_17d1::release({
                *t_4.p() = make_unique_6de3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStoreFloat64Offset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreFloat64Offset(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d2e);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreFloat64Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    568,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                568,
            ),
            unique_ptr_5d2e::release({
                *t_4.p() = make_unique_c309();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreFloat64Offset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadImmIndex_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadImmIndex_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadImmIndex_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadImmIndex_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadImmIndex_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadImmIndex_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadImmIndex_Test),
    pub Setup: unsafe fn(*mut RunLoadStoreTest_RunLoadImmIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadImmIndex_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadImmIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadImmIndex_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadImmIndex_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadImmIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadImmIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadImmIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadImmIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadImmIndex_i8(this as *mut RunLoadStoreTest, MachineType::Int8(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_u8(this as *mut RunLoadStoreTest, MachineType::Uint8(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_i16(this as *mut RunLoadStoreTest, MachineType::Int16(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_u16(this as *mut RunLoadStoreTest, MachineType::Uint16(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_i32(this as *mut RunLoadStoreTest, MachineType::Int32(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_u32(this as *mut RunLoadStoreTest, MachineType::Uint32(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_void_ptr(this as *mut RunLoadStoreTest, MachineType::Pointer(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_Tagged_Smi(
            this as *mut RunLoadStoreTest,
            MachineType::TaggedSigned(),
            kAligned,
        );
        RunLoadStoreTest::RunLoadImmIndex_Tagged_HeapObject(
            this as *mut RunLoadStoreTest,
            MachineType::TaggedPointer(),
            kAligned,
        );
        RunLoadStoreTest::RunLoadImmIndex_Tagged_Object(
            this as *mut RunLoadStoreTest,
            MachineType::AnyTagged(),
            kAligned,
        );
        RunLoadStoreTest::RunLoadImmIndex_f32(this as *mut RunLoadStoreTest, MachineType::Float32(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_f64(this as *mut RunLoadStoreTest, MachineType::Float64(), kAligned);
        RunLoadStoreTest::RunLoadImmIndex_isize(this as *mut RunLoadStoreTest, MachineType::Int64(), kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadImmIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadImmIndex_Test_test_info_() {
    *RunLoadStoreTest_RunLoadImmIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb89);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadImmIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                572,
            ),
            unique_ptr_fb89::release({
                *t_4.p() = make_unique_2136();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadImmIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadImmIndex_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadImmIndex_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadImmIndex_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadImmIndex_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadImmIndex_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadImmIndex_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadImmIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadImmIndex_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadImmIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadImmIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadImmIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadImmIndex_i16(this as *mut RunLoadStoreTest, MachineType::Int16(), kUnaligned);
        RunLoadStoreTest::RunLoadImmIndex_u16(this as *mut RunLoadStoreTest, MachineType::Uint16(), kUnaligned);
        RunLoadStoreTest::RunLoadImmIndex_i32(this as *mut RunLoadStoreTest, MachineType::Int32(), kUnaligned);
        RunLoadStoreTest::RunLoadImmIndex_u32(this as *mut RunLoadStoreTest, MachineType::Uint32(), kUnaligned);
        RunLoadStoreTest::RunLoadImmIndex_void_ptr(this as *mut RunLoadStoreTest, MachineType::Pointer(), kUnaligned);
        RunLoadStoreTest::RunLoadImmIndex_f32(this as *mut RunLoadStoreTest, MachineType::Float32(), kUnaligned);
        RunLoadStoreTest::RunLoadImmIndex_f64(this as *mut RunLoadStoreTest, MachineType::Float64(), kUnaligned);
        RunLoadStoreTest::RunLoadImmIndex_isize(this as *mut RunLoadStoreTest, MachineType::Int64(), kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadImmIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd7f);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadImmIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_cd7f::release({
                *t_4.p() = make_unique_05b1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadImmIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStore_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStore_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStore_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStore_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStore_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStore_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStore_Test),
    pub Setup: unsafe fn(*mut RunLoadStoreTest_RunLoadStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStore_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStore_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStore_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStore_i8(this as *mut RunLoadStoreTest, MachineType::Int8(), kAligned);
        RunLoadStoreTest::RunLoadStore_u8(this as *mut RunLoadStoreTest, MachineType::Uint8(), kAligned);
        RunLoadStoreTest::RunLoadStore_i16(this as *mut RunLoadStoreTest, MachineType::Int16(), kAligned);
        RunLoadStoreTest::RunLoadStore_u16(this as *mut RunLoadStoreTest, MachineType::Uint16(), kAligned);
        RunLoadStoreTest::RunLoadStore_i32(this as *mut RunLoadStoreTest, MachineType::Int32(), kAligned);
        RunLoadStoreTest::RunLoadStore_u32(this as *mut RunLoadStoreTest, MachineType::Uint32(), kAligned);
        RunLoadStoreTest::RunLoadStore_void_ptr(this as *mut RunLoadStoreTest, MachineType::Pointer(), kAligned);
        RunLoadStoreTest::RunLoadStore_Tagged_Smi(this as *mut RunLoadStoreTest, MachineType::TaggedSigned(), kAligned);
        RunLoadStoreTest::RunLoadStore_Tagged_HeapObject(
            this as *mut RunLoadStoreTest,
            MachineType::TaggedPointer(),
            kAligned,
        );
        RunLoadStoreTest::RunLoadStore_Tagged_Object(this as *mut RunLoadStoreTest, MachineType::AnyTagged(), kAligned);
        RunLoadStoreTest::RunLoadStore_f32(this as *mut RunLoadStoreTest, MachineType::Float32(), kAligned);
        RunLoadStoreTest::RunLoadStore_f64(this as *mut RunLoadStoreTest, MachineType::Float64(), kAligned);
        RunLoadStoreTest::RunLoadStore_isize(this as *mut RunLoadStoreTest, MachineType::Int64(), kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStore_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_86b9);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    608,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                608,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                608,
            ),
            unique_ptr_86b9::release({
                *t_4.p() = make_unique_70ed();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStore_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStore_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStore_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStore_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStore_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStore_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStore_Test),
    pub Setup: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStore_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStore_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStore_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStore_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStore_i16(this as *mut RunLoadStoreTest, MachineType::Int16(), kUnaligned);
        RunLoadStoreTest::RunLoadStore_u16(this as *mut RunLoadStoreTest, MachineType::Uint16(), kUnaligned);
        RunLoadStoreTest::RunLoadStore_i32(this as *mut RunLoadStoreTest, MachineType::Int32(), kUnaligned);
        RunLoadStoreTest::RunLoadStore_u32(this as *mut RunLoadStoreTest, MachineType::Uint32(), kUnaligned);
        RunLoadStoreTest::RunLoadStore_void_ptr(this as *mut RunLoadStoreTest, MachineType::Pointer(), kUnaligned);
        RunLoadStoreTest::RunLoadStore_f32(this as *mut RunLoadStoreTest, MachineType::Float32(), kUnaligned);
        RunLoadStoreTest::RunLoadStore_f64(this as *mut RunLoadStoreTest, MachineType::Float64(), kUnaligned);
        RunLoadStoreTest::RunLoadStore_isize(this as *mut RunLoadStoreTest, MachineType::Int64(), kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStore_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6d55_a6d55);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    629,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                629,
            ),
            __Cr_unique_ptr_6d55_a6d55::release({
                *t_4.p() = make_unique_9af5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_i16(this as *mut RunLoadStoreTest, MachineType::Int16());
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_u16(
            this as *mut RunLoadStoreTest,
            MachineType::Uint16(),
        );
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_i32(this as *mut RunLoadStoreTest, MachineType::Int32());
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_u32(
            this as *mut RunLoadStoreTest,
            MachineType::Uint32(),
        );
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_void_ptr(
            this as *mut RunLoadStoreTest,
            MachineType::Pointer(),
        );
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_f32(
            this as *mut RunLoadStoreTest,
            MachineType::Float32(),
        );
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_f64(
            this as *mut RunLoadStoreTest,
            MachineType::Float64(),
        );
        RunLoadStoreTest::RunUnalignedLoadStoreUnalignedAccess_isize(
            this as *mut RunLoadStoreTest,
            MachineType::Int64(),
        );
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5671);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreUnalignedAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    642,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                642,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                642,
            ),
            unique_ptr_5671::release({
                *t_4.p() = make_unique_c5bb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreUnalignedAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreSignExtend32_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreSignExtend32_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend32_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend32_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend32_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend32_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend32_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStoreSignExtend32_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStoreSignExtend32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStoreSignExtend32_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStoreSignExtend32_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStoreSignExtend32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStoreSignExtend32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStoreSignExtend32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStoreSignExtend32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreSignExtend32(this as *mut RunLoadStoreTest, kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStoreSignExtend32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStoreSignExtend32_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStoreSignExtend32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f785);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStoreSignExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    655,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                655,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                655,
            ),
            unique_ptr_f785::release({
                *t_4.p() = make_unique_07ce();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStoreSignExtend32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreSignExtend32(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56a9);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreSignExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    659,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                659,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                659,
            ),
            unique_ptr_56a9::release({
                *t_4.p() = make_unique_dee4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreSignExtend32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreZeroExtend32_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend32_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend32_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend32_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend32_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend32_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStoreZeroExtend32_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStoreZeroExtend32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStoreZeroExtend32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStoreZeroExtend32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreZeroExtend32(this as *mut RunLoadStoreTest, kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStoreZeroExtend32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfee);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStoreZeroExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                663,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                663,
            ),
            unique_ptr_cfee::release({
                *t_4.p() = make_unique_06de();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStoreZeroExtend32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreZeroExtend32(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a4b);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreZeroExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    667,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                667,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                667,
            ),
            unique_ptr_0a4b::release({
                *t_4.p() = make_unique_6c40();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreSignExtend64_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreSignExtend64_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend64_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend64_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend64_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend64_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend64_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunLoadStoreSignExtend64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStoreSignExtend64_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStoreSignExtend64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStoreSignExtend64_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStoreSignExtend64_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStoreSignExtend64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStoreSignExtend64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStoreSignExtend64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStoreSignExtend64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreSignExtend64(this as *mut RunLoadStoreTest, kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStoreSignExtend64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStoreSignExtend64_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStoreSignExtend64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3773);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStoreSignExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    673,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                673,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                673,
            ),
            unique_ptr_3773::release({
                *t_4.p() = __Cr_make_unique_d783_712_8d783();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStoreSignExtend64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreSignExtend64(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc0d);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreSignExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    677,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                677,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                677,
            ),
            unique_ptr_dc0d::release({
                *t_4.p() = make_unique_b8bd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreSignExtend64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreZeroExtend64_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend64_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend64_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend64_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend64_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend64_Test),
    pub Setup:
        unsafe fn(*mut RunLoadStoreTest_RunLoadStoreZeroExtend64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStoreZeroExtend64_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStoreZeroExtend64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStoreZeroExtend64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStoreZeroExtend64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreZeroExtend64(this as *mut RunLoadStoreTest, kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStoreZeroExtend64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5670);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStoreZeroExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    681,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                681,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                681,
            ),
            unique_ptr_5670::release({
                *t_4.p() = make_unique_4732();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStoreZeroExtend64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::RunLoadStoreZeroExtend64(this as *mut RunLoadStoreTest, kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d751);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreZeroExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                685,
            ),
            unique_ptr_d751::release({
                *t_4.p() = make_unique_eed3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreZeroExtend64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreTruncation_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunLoadStoreTruncation_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreTruncation_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreTruncation_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreTruncation_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreTruncation_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreTruncation_Test),
    pub Setup: unsafe fn(*mut RunLoadStoreTest_RunLoadStoreTruncation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunLoadStoreTruncation_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunLoadStoreTruncation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunLoadStoreTruncation_Test_vtable {
        destroy: RunLoadStoreTest_RunLoadStoreTruncation_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunLoadStoreTruncation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunLoadStoreTruncation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunLoadStoreTruncation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunLoadStoreTruncation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::LoadStoreTruncation_i8(this as *mut RunLoadStoreTest, MachineType::Int8(), kAligned);
        RunLoadStoreTest::LoadStoreTruncation_i16(this as *mut RunLoadStoreTest, MachineType::Int16(), kAligned);
    }
}

pub static RunLoadStoreTest_RunLoadStoreTruncation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunLoadStoreTruncation_Test_test_info_() {
    *RunLoadStoreTest_RunLoadStoreTruncation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99db);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunLoadStoreTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    691,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                691,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                691,
            ),
            unique_ptr_99db::release({
                *t_4.p() = make_unique_96ef();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunLoadStoreTruncation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test {
    pub base: RunLoadStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_vtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test),
    pub delete: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test),
    pub SetUp: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test),
    pub TearDown: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test),
    pub TestBody: unsafe fn(*mut RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test),
    pub Setup: unsafe fn(
        *mut RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_vtable {
        destroy: RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test::dtor,
        delete: |p0| unsafe {
            RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunLoadStoreTest::ctor(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunLoadStoreTest::LoadStoreTruncation_i16(this as *mut RunLoadStoreTest, MachineType::Int16(), kUnaligned);
    }
}

pub static RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_test_info_() {
    *RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1128);
        string::ctor_0(t_1.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnalignedLoadStoreTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    696,
                );
                t_2.live()
            },
            GetTypeId_RunLoadStoreTest(),
            SuiteApiResolver_RunLoadStoreTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                696,
            ),
            SuiteApiResolver_RunLoadStoreTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                696,
            ),
            unique_ptr_1128::release({
                *t_4.p() = make_unique_2437();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTest_RunUnalignedLoadStoreTruncation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunLoadStoreTest::dtor(this as *mut RunLoadStoreTest); }
}
