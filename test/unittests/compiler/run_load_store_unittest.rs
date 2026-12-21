// Copyright 2016 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/run-load-store-unittest.cc

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::memory::{
    UniquePtrRunLoadStoreTestRunLoadImmIndexTest, UniquePtrRunLoadStoreTestRunLoadInt32OffsetTest,
    UniquePtrRunLoadStoreTestRunLoadInt32Test, UniquePtrRunLoadStoreTestRunLoadStoreFloat32OffsetTest,
    UniquePtrRunLoadStoreTestRunLoadStoreFloat64OffsetTest, UniquePtrRunLoadStoreTestRunLoadStoreSignExtend32Test,
    UniquePtrRunLoadStoreTestRunLoadStoreSignExtend64Test, UniquePtrRunLoadStoreTestRunLoadStoreTest,
    UniquePtrRunLoadStoreTestRunLoadStoreTruncationTest, UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend32Test,
    UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend64Test, UniquePtrRunLoadStoreTestRunUnalignedLoadImmIndexTest,
    UniquePtrRunLoadStoreTestRunUnalignedLoadInt32OffsetTest, UniquePtrRunLoadStoreTestRunUnalignedLoadInt32Test,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTest,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTruncationTest,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test,
    UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, check_ne, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, ZAP_VALUE};
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::overflowing_math::{add_with_wraparound, mul_with_wraparound_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq};
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest;
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest::{CmpEqImpl, CmpNeImpl};
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, RawMachineAssemblerTester, check_eq_f32, check_eq_f64, check_eq_i16,
    check_eq_i32, check_eq_i8, check_eq_isize, check_eq_u16, check_eq_u32, check_eq_u8, check_eq_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_load_store_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestAlignment {
    Aligned,
    Unaligned,
}

// This is America!

pub unsafe fn compute_offset(real_address: Ptr<rt::c_void>, offset: i32) -> Ptr<u8> {
    Ptr::new((real_address.raw() as usize).wrapping_sub(offset as usize) as *mut u8)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(RunLoadStoreTest, base: TestWithIsolateAndZone);

impl RunLoadStoreTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_load_int32(&self, t: TestAlignment) {
        rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut p1: i32 = 0; // loads directly from this location.
        if matches!(t, TestAlignment::Aligned) {
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                    p1.p().cast(),
                    MachineType::Int32(),
                    0,
                ),
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load_from_pointer(
                    p1.p().cast(),
                    MachineType::Int32(),
                    0,
                ),
            );
        } else {
            unreachable!();
        }
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            p1 = i;
            check_eq!(p1, m.call(), c"p1 == m.Call()");
        }
    }

    #[inline]
    pub unsafe fn run_load_int32_offset(&self, t: TestAlignment) {
        let mut p1: i32 = 0; // loads directly from this location.
        let mut offsets: [i32; 10] = [-2000000, -100, -101, 1, 3, 7, 120, 2000, 2000000000, 0xFF];
        let mut i: usize = 0;
        while i < arraysize!(offsets) {
            {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let offset = *offsets.p().cast::<i32>().add(i);
                let pointer = compute_offset(p1.p().cast(), offset);
                // generate load [#base + #index]
                if matches!(t, TestAlignment::Aligned) {
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(
                        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                            pointer.cast(),
                            MachineType::Int32(),
                            offset,
                        ),
                    );
                } else if matches!(t, TestAlignment::Unaligned) {
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(
                        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load_from_pointer(
                            pointer.cast(),
                            MachineType::Int32(),
                            offset,
                        ),
                    );
                } else {
                    unreachable!();
                }
                let range = ValueHelper::int32_vector();
                for j in rt::values(range.begin(), range.end()) {
                    p1 = j;
                    check_eq!(p1, m.call(), c"p1 == m.Call()");
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn run_load_store_float32_offset(&self, t: TestAlignment) {
        let mut p1: f32 = 0.0; // loads directly from this location.
        let mut p2: f32 = 0.0; // and stores directly into this location.
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let magic = add_with_wraparound(0x2342AABB, mul_with_wraparound_i32(i, 3));
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let offset = i;
            let from = compute_offset(p1.p().cast(), offset);
            let to = compute_offset(p2.p().cast(), offset);
            // generate load [#base + #index]
            if matches!(t, TestAlignment::Aligned) {
                let load = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(
                    MachineType::Float32(),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(from.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    MachineRepresentation::Float32,
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(to.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(
                    MachineType::Float32(),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(from.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    MachineRepresentation::Float32,
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(to.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                    load,
                );
            } else {
                unreachable!();
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(magic));
            let range_2 = ValueHelper::float32_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                p1 = j;
                p2 = j - 5.0;
                check_eq!(magic, m.call(), c"magic == m.Call()");
                check_double_eq!(p1 as f64, p2 as f64, c"DoubleWrapper(p1) == DoubleWrapper(p2)");
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_float64_offset(&self, t: TestAlignment) {
        let mut p1: f64 = 0.0; // loads directly from this location.
        let mut p2: f64 = 0.0; // and stores directly into this location.
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let magic = add_with_wraparound(0x2342AABB, mul_with_wraparound_i32(i, 3));
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let offset = i;
            let from = compute_offset(p1.p().cast(), offset);
            let to = compute_offset(p2.p().cast(), offset);
            // generate load [#base + #index]
            if matches!(t, TestAlignment::Aligned) {
                let load = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(
                    MachineType::Float64(),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(from.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    MachineRepresentation::Float64,
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(to.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(
                    MachineType::Float64(),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(from.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    MachineRepresentation::Float64,
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(to.cast()),
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(offset as isize),
                    load,
                );
            } else {
                unreachable!();
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(magic));
            let range_2 = ValueHelper::float64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                p1 = j;
                p2 = j - 5.0;
                check_eq!(magic, m.call(), c"magic == m.Call()");
                check_double_eq!(p1, p2, c"DoubleWrapper(p1) == DoubleWrapper(p2)");
            }
        }
    }

    /// Initializes the buffer with some raw data respecting requested
    /// representation of the values.
    #[inline]
    pub unsafe fn init_buffer<CType: Copy>(&self, buffer: Ptr<CType>, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<CType>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer.cast::<u8>();
            for i in 0..buffer_size {
                *raw.add(i).m() = (i.wrapping_add(buffer_size) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = self.i_isolate();
        let smi_view = buffer.add(0).cast::<TaggedSmi>();
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(buffer.add(0).cast::<rt::c_void>(), isolate.roots_table().cast::<rt::c_void>(), buffer_size);
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_imm_index<CType: Copy>(&self, type_: MachineType, t: TestAlignment)
    where
        BufferedRawMachineAssemblerTester<CType>: Construct + Return + Call<CType>,
        CType: CheckEq,
    {
        let num_elems: i32 = 16;
        rt::local!(buffer, [CType; 16]);
        self.init_buffer::<CType>(buffer.cast(), num_elems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..num_elems {
                rt::object!(
                    BufferedRawMachineAssemblerTester<CType>,
                    m = <BufferedRawMachineAssemblerTester<CType> as Construct>::construct(
                        self.i_isolate(),
                        self.zone()
                    )
                );
                let mut base_pointer =
                    compute_offset(buffer[0].p().cast(), offset.wrapping_mul(size_of::<CType>() as i32))
                        .cast::<CType>();
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = m.base_raw_machine_assembler.pointer_constant(base_pointer.cast());
                let index =
                    m.base_raw_machine_assembler.int32_constant((offset + i).wrapping_mul(size_of::<CType>() as i32));
                if matches!(t, TestAlignment::Aligned) {
                    <BufferedRawMachineAssemblerTester<CType> as Return>::return_(
                        &m,
                        m.base_raw_machine_assembler.load_with_index(type_, base, index),
                    );
                } else if matches!(t, TestAlignment::Unaligned) {
                    <BufferedRawMachineAssemblerTester<CType> as Return>::return_(
                        &m,
                        m.base_raw_machine_assembler.unaligned_load(type_, base, index),
                    );
                } else {
                    unreachable!();
                }
                <CType as CheckEq>::check_eq(
                    *buffer.cast::<CType>().offset(i as isize),
                    <BufferedRawMachineAssemblerTester<CType> as Call<CType>>::call(&m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn run_load_imm_index_tagged<CType: Copy>(&self, type_: MachineType, t: TestAlignment)
    where
        CType: New + atomic_load_store_codegen_unittest::CheckEq,
        Self: InitBuffer<CType>,
        BufferedRawMachineAssemblerTester<CType>: atomic_load_store_codegen_unittest::Construct,
    {
        let num_elems: i32 = 16;
        rt::local!(buffer, [CType; 16]);
        rt::construct_array(buffer.cast::<CType>(), rt::len(buffer), |e_1| *e_1.m() = <CType as New>::new());
        <Self as InitBuffer<CType>>::init_buffer(self, buffer.cast(), num_elems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..num_elems {
                rt::object!(BufferedRawMachineAssemblerTester<CType>, m = <BufferedRawMachineAssemblerTester<CType> as atomic_load_store_codegen_unittest::Construct>::construct(self.i_isolate(), self.zone()));
                let mut base_pointer =
                    compute_offset(buffer[0].p().cast(), offset.wrapping_mul(size_of::<CType>() as i32))
                        .cast::<CType>();
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = m.base_raw_machine_assembler.pointer_constant(base_pointer.cast());
                let index =
                    m.base_raw_machine_assembler.int32_constant((offset + i).wrapping_mul(size_of::<CType>() as i32));
                if matches!(t, TestAlignment::Aligned) {
                    m.return_(m.base_raw_machine_assembler.load_with_index(type_, base, index));
                } else if matches!(t, TestAlignment::Unaligned) {
                    m.return_(m.base_raw_machine_assembler.unaligned_load(type_, base, index));
                } else {
                    unreachable!();
                }
                <CType as atomic_load_store_codegen_unittest::CheckEq>::check_eq(
                    *buffer.cast::<CType>().offset(i as isize),
                    m.call_2(),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn run_load_store<CType: Copy>(&self, type_: MachineType, t: TestAlignment)
    where
        CType: New + CmpNeImpl<Ptr<CType>> + atomic_load_store_codegen_unittest::CheckEq + CmpEqImpl<Ptr<CType>>,
        Self: InitBuffer<CType>,
    {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [CType; 16]);
        rt::construct_array(in_buffer.cast::<CType>(), rt::len(in_buffer), |e_1| *e_1.m() = <CType as New>::new());
        rt::local!(out_buffer, [CType; 16]);
        rt::construct_array(out_buffer.cast::<CType>(), rt::len(out_buffer), |e_2| *e_2.m() = <CType as New>::new());
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = <CType as New>::new();
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<CType>());
        <Self as InitBuffer<CType>>::init_buffer(self, in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(self.i_isolate(), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<CType>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<CType>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<CType>().offset(z as isize).m() = zap_value;
            }
            let _cmp = <CType as CmpNeImpl<Ptr<CType>>>::cmp_ne_impl(
                *in_buffer.cast::<CType>().offset(x as isize),
                *out_buffer.cast::<CType>().offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            <CType as atomic_load_store_codegen_unittest::CheckEq>::check_eq(
                *in_buffer.cast::<CType>().offset(x as isize),
                *out_buffer.cast::<CType>().offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = <CType as CmpEqImpl<Ptr<CType>>>::cmp_eq_impl(
                        zap_value,
                        *out_buffer.cast::<CType>().offset(z as isize),
                    );
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn init_buffer_u8(&self, buffer: Ptr<u8>, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<u8>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer;
            for i in 0..buffer_size {
                *raw.add(i).m() = (i.wrapping_add(buffer_size) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = TestWithIsolate::i_isolate(self);
        let smi_view = buffer.add(0).cast::<TaggedSmi>();
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(buffer.add(0).cast::<rt::c_void>(), isolate.roots_table().cast::<rt::c_void>(), buffer_size);
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn init_buffer_smi(&self, buffer: Ptr<TaggedSmi>, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<TaggedSmi>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer.cast::<u8>();
            for i in 0..buffer_size {
                *raw.add(i).m() = (i.wrapping_add(buffer_size) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = TestWithIsolate::i_isolate(self);
        let smi_view = buffer.add(0);
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(buffer.add(0).cast::<rt::c_void>(), isolate.roots_table().cast::<rt::c_void>(), buffer_size);
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_imm_index_u8(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(buffer, [u8; 16]);
        self.init_buffer_u8(buffer.cast(), num_elems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..num_elems {
                rt::object!(
                    m = BufferedRawMachineAssemblerTester::<u8>::construct(
                        TestWithIsolate::i_isolate(self),
                        self.zone()
                    )
                );
                let mut base_pointer =
                    compute_offset(buffer[0].p().cast(), offset.wrapping_mul(size_of::<u8>() as i32));
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = m.base_raw_machine_assembler.pointer_constant(base_pointer.cast());
                let index =
                    m.base_raw_machine_assembler.int32_constant((offset + i).wrapping_mul(size_of::<u8>() as i32));
                if matches!(t, TestAlignment::Aligned) {
                    m.return_u8(m.base_raw_machine_assembler.load_with_index(type_, base, index));
                } else if matches!(t, TestAlignment::Unaligned) {
                    m.return_u8(m.base_raw_machine_assembler.unaligned_load(type_, base, index));
                } else {
                    unreachable!();
                }
                check_eq_u8(*buffer.cast::<u8>().offset(i as isize), m.call());
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn run_load_store_f64(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [f64; 16]);
        rt::local!(out_buffer, [f64; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = 0.0f64;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<f64>());
        self.init_buffer::<f64>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<f64>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<f64>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<f64>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<f64>().offset(x as isize),
                *out_buffer.cast::<f64>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_f64(*in_buffer.cast::<f64>().offset(x as isize), *out_buffer.cast::<f64>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<f64>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_f32(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [f32; 16]);
        rt::local!(out_buffer, [f32; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = 0.0f32;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<f32>());
        self.init_buffer::<f32>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<f32>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<f32>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<f32>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<f32>().offset(x as isize),
                *out_buffer.cast::<f32>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_f32(*in_buffer.cast::<f32>().offset(x as isize), *out_buffer.cast::<f32>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<f32>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_i32(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [i32; 16]);
        rt::local!(out_buffer, [i32; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: i32 = 0;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<i32>());
        self.init_buffer::<i32>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<i32>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<i32>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<i32>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<i32>().offset(x as isize),
                *out_buffer.cast::<i32>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_i32(*in_buffer.cast::<i32>().offset(x as isize), *out_buffer.cast::<i32>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<i32>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_isize(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [isize; 16]);
        rt::local!(out_buffer, [isize; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: isize = 0;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<isize>());
        self.init_buffer::<isize>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<isize>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<isize>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<isize>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<isize>().offset(x as isize),
                *out_buffer.cast::<isize>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_isize(
                *in_buffer.cast::<isize>().offset(x as isize),
                *out_buffer.cast::<isize>().offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<isize>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_i16(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [i16; 16]);
        rt::local!(out_buffer, [i16; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: i16 = 0;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<i16>());
        self.init_buffer::<i16>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<i16>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<i16>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<i16>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<i16>().offset(x as isize),
                *out_buffer.cast::<i16>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_i16(*in_buffer.cast::<i16>().offset(x as isize), *out_buffer.cast::<i16>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<i16>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_i8(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [i8; 16]);
        rt::local!(out_buffer, [i8; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: i8 = 0;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<i8>());
        self.init_buffer::<i8>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<i8>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<i8>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<i8>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<i8>().offset(x as isize),
                *out_buffer.cast::<i8>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_i8(*in_buffer.cast::<i8>().offset(x as isize), *out_buffer.cast::<i8>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<i8>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_u8(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: u8 = 0;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<u8>());
        self.init_buffer_u8(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<u8>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<u8>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<u8>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<u8>().offset(x as isize),
                *out_buffer.cast::<u8>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_u8(*in_buffer.cast::<u8>().offset(x as isize), *out_buffer.cast::<u8>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<u8>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_u32(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [u32; 16]);
        rt::local!(out_buffer, [u32; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: u32 = 0;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<u32>());
        self.init_buffer::<u32>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<u32>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<u32>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<u32>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<u32>().offset(x as isize),
                *out_buffer.cast::<u32>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_u32(*in_buffer.cast::<u32>().offset(x as isize), *out_buffer.cast::<u32>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<u32>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_u16(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [u16; 16]);
        rt::local!(out_buffer, [u16; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: u16 = 0;
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<u16>());
        self.init_buffer::<u16>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<u16>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<u16>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<u16>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<u16>().offset(x as isize),
                *out_buffer.cast::<u16>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_u16(*in_buffer.cast::<u16>().offset(x as isize), *out_buffer.cast::<u16>().offset(y as isize));
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *out_buffer.cast::<u16>().offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_void(&self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [Ptr<rt::c_void>; 16]);
        rt::local!(out_buffer, [Ptr<rt::c_void>; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = Ptr::<rt::c_void>::null();
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<Ptr<rt::c_void>>());
        self.init_buffer::<Ptr<rt::c_void>>(in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<Ptr<rt::c_void>>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<Ptr<rt::c_void>>()) + offset as usize) as isize);
            if matches!(t, TestAlignment::Aligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_with_index(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_node(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<Ptr<rt::c_void>>().offset(z as isize).m() = zap_value;
            }
            check_ne!(
                *in_buffer.cast::<Ptr<rt::c_void>>().offset(x as isize),
                *out_buffer.cast::<Ptr<rt::c_void>>().offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            check_eq_void(
                *in_buffer.cast::<Ptr<rt::c_void>>().offset(x as isize),
                *out_buffer.cast::<Ptr<rt::c_void>>().offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    check_eq!(
                        zap_value,
                        *out_buffer.cast::<Ptr<rt::c_void>>().offset(z as isize),
                        c"zap_value == out_buffer[z]"
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_f64(&self, type_: MachineType) {
        let mut in_ = 0.0f64;
        let mut out = 0.0f64;
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<f64>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<f64>());
            for y in 0..size_of::<f64>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(out.p().cast(), out_buffer.cast::<u8>().offset(y as isize).cast(), size_of::<f64>());
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_f64(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_f32(&self, type_: MachineType) {
        let mut in_ = 0.0f32;
        let mut out = 0.0f32;
        rt::local!(in_buffer, [u8; 8]);
        rt::local!(out_buffer, [u8; 8]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<f32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<f32>());
            for y in 0..size_of::<f32>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(out.p().cast(), out_buffer.cast::<u8>().offset(y as isize).cast(), size_of::<f32>());
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_f32(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_i32(&self, type_: MachineType) {
        let mut in_: i32 = 0;
        let mut out: i32 = 0;
        rt::local!(in_buffer, [u8; 8]);
        rt::local!(out_buffer, [u8; 8]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<i32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<i32>());
            for y in 0..size_of::<i32>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(out.p().cast(), out_buffer.cast::<u8>().offset(y as isize).cast(), size_of::<i32>());
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_i32(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_isize(&self, type_: MachineType) {
        let mut in_: isize = 0;
        let mut out: isize = 0;
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<isize>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<isize>());
            for y in 0..size_of::<isize>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(out.p().cast(), out_buffer.cast::<u8>().offset(y as isize).cast(), size_of::<isize>());
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_isize(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_i16(&self, type_: MachineType) {
        let mut in_: i16 = 0;
        let mut out: i16 = 0;
        let mut in_buffer = rt::room!([u8; 4]);
        let mut out_buffer = rt::room!([u8; 4]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<i16>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.p().cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<i16>());
            for y in 0..size_of::<i16>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.p().cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.p().cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(out.p().cast(), out_buffer.p().cast::<u8>().offset(y as isize).cast(), size_of::<i16>());
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_i16(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_u32(&self, type_: MachineType) {
        let mut in_: u32 = 0;
        let mut out: u32 = 0;
        rt::local!(in_buffer, [u8; 8]);
        rt::local!(out_buffer, [u8; 8]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<u32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<u32>());
            for y in 0..size_of::<u32>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(out.p().cast(), out_buffer.cast::<u8>().offset(y as isize).cast(), size_of::<u32>());
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_u32(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_u16(&self, type_: MachineType) {
        let mut in_: u16 = 0;
        let mut out: u16 = 0;
        let mut in_buffer = rt::room!([u8; 4]);
        let mut out_buffer = rt::room!([u8; 4]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<u16>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.p().cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<u16>());
            for y in 0..size_of::<u16>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.p().cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.p().cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(out.p().cast(), out_buffer.p().cast::<u8>().offset(y as isize).cast(), size_of::<u16>());
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_u16(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_void(&self, type_: MachineType) {
        let mut in_ = Ptr::<rt::c_void>::null();
        let mut out = Ptr::<rt::c_void>::null();
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        self.init_buffer(in_.p(), 1, type_);
        for x in 0..size_of::<Ptr<rt::c_void>>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(in_buffer.cast::<u8>().offset(x as isize).cast(), in_.p().cast(), size_of::<Ptr<rt::c_void>>());
            for y in 0..size_of::<Ptr<rt::c_void>>() as i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
                );
                let ok: i32 = 0x29000i32.wrapping_add(x);
                let in_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
                let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(x as isize);
                let load =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load(type_, in_base, in_index);
                let out_base =
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
                let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(y as isize);
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_with_value(
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
                check_eq!(ok, m.call(), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    out.p().cast(),
                    out_buffer.cast::<u8>().offset(y as isize).cast(),
                    size_of::<Ptr<rt::c_void>>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                check_eq_void(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_sign_extend32(&self, t: TestAlignment) {
        let mut buffer = rt::room!([i32; 4]);
        rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let load8 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            buffer[0].p().cast(),
            MachineType::Int8(),
            0,
        );
        if matches!(t, TestAlignment::Aligned) {
            let load16 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Int16(),
                0,
            );
            let load32 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Int32(),
                0,
            );
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_to_pointer(
                buffer[1].p().cast(),
                MachineRepresentation::Word32,
                load8,
            );
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_to_pointer(
                buffer[2].p().cast(),
                MachineRepresentation::Word32,
                load16,
            );
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_to_pointer(
                buffer[3].p().cast(),
                MachineRepresentation::Word32,
                load32,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let load16 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Int16(),
                0,
            );
            let load32 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Int32(),
                0,
            );
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_to_pointer(
                buffer[1].p().cast(),
                MachineRepresentation::Word32,
                load8,
            );
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_to_pointer(
                buffer[2].p().cast(),
                MachineRepresentation::Word32,
                load16,
            );
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_to_pointer(
                buffer[3].p().cast(),
                MachineRepresentation::Word32,
                load32,
            );
        } else {
            unreachable!();
        }
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(load8);
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            buffer[0] = i;
            let _cmp = (i & 0xFF) as i8 as i32 == m.call();
            rt::check!(_cmp, v8_fatal, c"static_cast<int8_t>(i & 0xFF) == m.Call()");
            let _cmp = (i & 0xFF) as i8 as i32 == buffer[1];
            rt::check!(_cmp, v8_fatal, c"static_cast<int8_t>(i & 0xFF) == buffer[1]");
            let _cmp = (i & 0xFFFF) as i16 as i32 == buffer[2];
            rt::check!(_cmp, v8_fatal, c"static_cast<int16_t>(i & 0xFFFF) == buffer[2]");
            check_eq!(i, buffer[3], c"i == buffer[3]");
        }
    }

    #[inline]
    pub unsafe fn run_load_store_zero_extend32(&self, t: TestAlignment) {
        let mut buffer = rt::room!([u32; 4]);
        rt::object!(m = RawMachineAssemblerTester::<u32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let load8 = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).load_from_pointer(
            buffer[0].p().cast(),
            MachineType::Uint8(),
            0,
        );
        if matches!(t, TestAlignment::Aligned) {
            let load16 = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint16(),
                0,
            );
            let load32 = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint32(),
                0,
            );
            rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).store_to_pointer(
                buffer[1].p().cast(),
                MachineRepresentation::Word32,
                load8,
            );
            rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).store_to_pointer(
                buffer[2].p().cast(),
                MachineRepresentation::Word32,
                load16,
            );
            rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).store_to_pointer(
                buffer[3].p().cast(),
                MachineRepresentation::Word32,
                load32,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let load16 = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).unaligned_load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint16(),
                0,
            );
            let load32 = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).unaligned_load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint32(),
                0,
            );
            rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).store_to_pointer(
                buffer[1].p().cast(),
                MachineRepresentation::Word32,
                load8,
            );
            rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).unaligned_store_to_pointer(
                buffer[2].p().cast(),
                MachineRepresentation::Word32,
                load16,
            );
            rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).unaligned_store_to_pointer(
                buffer[3].p().cast(),
                MachineRepresentation::Word32,
                load32,
            );
        }
        rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).return_(load8);
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            buffer[0] = i;
            check_eq!(i & 0xFF, m.call(), c"(i & 0xFF) == m.Call()");
            check_eq!(i & 0xFF, buffer[1], c"(i & 0xFF) == buffer[1]");
            check_eq!(i & 0xFFFF, buffer[2], c"(i & 0xFFFF) == buffer[2]");
            check_eq!(i, buffer[3], c"i == buffer[3]");
        }
    }

    #[inline]
    pub unsafe fn run_load_store_sign_extend64(&self, t: TestAlignment) {
        // TODO(titzer): sign extension of loads to 64-bit.
    }

    #[inline]
    pub unsafe fn run_load_store_zero_extend64(&self, t: TestAlignment) {
        if SYSTEM_POINTER_SIZE < 8 {
            return;
        }
        rt::local!(buffer, [usize; 5]);
        rt::object!(m = RawMachineAssemblerTester::<usize>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let load8 = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).load_from_pointer(
            buffer[0].p().cast(),
            MachineType::Uint8(),
            0,
        );
        if matches!(t, TestAlignment::Aligned) {
            let load16 = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint16(),
                0,
            );
            let load32 = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint32(),
                0,
            );
            let load64 = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint64(),
                0,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).store_to_pointer(
                buffer[1].p().cast(),
                MachineRepresentation::Word64,
                load8,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).store_to_pointer(
                buffer[2].p().cast(),
                MachineRepresentation::Word64,
                load16,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).store_to_pointer(
                buffer[3].p().cast(),
                MachineRepresentation::Word64,
                load32,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).store_to_pointer(
                buffer[4].p().cast(),
                MachineRepresentation::Word64,
                load64,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let load16 = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).unaligned_load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint16(),
                0,
            );
            let load32 = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).unaligned_load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint32(),
                0,
            );
            let load64 = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).unaligned_load_from_pointer(
                buffer[0].p().cast(),
                MachineType::Uint64(),
                0,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).store_to_pointer(
                buffer[1].p().cast(),
                MachineRepresentation::Word64,
                load8,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).unaligned_store_to_pointer(
                buffer[2].p().cast(),
                MachineRepresentation::Word64,
                load16,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).unaligned_store_to_pointer(
                buffer[3].p().cast(),
                MachineRepresentation::Word64,
                load32,
            );
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).unaligned_store_to_pointer(
                buffer[4].p().cast(),
                MachineRepresentation::Word64,
                load64,
            );
        } else {
            unreachable!();
        }
        rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).return_(load8);
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            buffer.m()[0] = i;
            check_eq!(i & 0xFF, m.call_2(), c"(i & 0xFF) == m.Call()");
            check_eq!(i & 0xFF, buffer[1], c"(i & 0xFF) == buffer[1]");
            check_eq!(i & 0xFFFF, buffer[2], c"(i & 0xFFFF) == buffer[2]");
            check_eq!(i & 0xFFFFFFFF, buffer[3], c"(i & 0xFFFFFFFF) == buffer[3]");
            check_eq!(i, buffer[4], c"i == buffer[4]");
        }
    }

    #[inline]
    pub unsafe fn load_store_truncation_i16(&self, representation: MachineType, t: TestAlignment) {
        let mut input: i16 = 0;
        rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let ap1: Ptr<Node>;
        if matches!(t, TestAlignment::Aligned) {
            let a = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                input.p().cast(),
                representation,
                0,
            );
            ap1 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int32_add(a, rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(1));
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_to_pointer(
                input.p().cast(),
                representation.representation(),
                ap1,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let a = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load_from_pointer(
                input.p().cast(),
                representation,
                0,
            );
            ap1 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int32_add(a, rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(1));
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_to_pointer(
                input.p().cast(),
                representation.representation(),
                ap1,
            );
        } else {
            unreachable!();
        }
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(ap1);
        let max: i16 = i16::MAX;
        let min: i16 = i16::MIN;
        // Test upper bound.
        input = max;
        check_eq!(max as i32 + 1, m.call(), c"max + 1 == m.Call()");
        check_eq!(min, input, c"min == input");
        // Test lower bound.
        input = min;
        let _cmp = max.wrapping_add(2) as i32 == m.call();
        rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(max + 2) == m.Call()");
        let _cmp = min as i32 + 1 == input as i32;
        rt::check!(_cmp, v8_fatal, c"min + 1 == input");
        // Test all one byte values that are not one byte bounds.
        for i in -127..127i32 {
            input = i as i16;
            let expected: i32 = if i >= 0 { i + 1 } else { max as i32 + (i - min as i32) + 2 };
            let _cmp = expected as i16 as i32 == m.call();
            rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(expected) == m.Call()");
            check_eq!((i + 1) as i16, input, c"static_cast<IntType>(i + 1) == input");
        }
    }

    #[inline]
    pub unsafe fn load_store_truncation_i8(&self, representation: MachineType, t: TestAlignment) {
        let mut input: i8 = 0;
        rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let ap1: Ptr<Node>;
        if matches!(t, TestAlignment::Aligned) {
            let a = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                input.p().cast(),
                representation,
                0,
            );
            ap1 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int32_add(a, rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(1));
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).store_to_pointer(
                input.p().cast(),
                representation.representation(),
                ap1,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let a = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_load_from_pointer(
                input.p().cast(),
                representation,
                0,
            );
            ap1 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int32_add(a, rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(1));
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).unaligned_store_to_pointer(
                input.p().cast(),
                representation.representation(),
                ap1,
            );
        } else {
            unreachable!();
        }
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(ap1);
        let max: i8 = i8::MAX;
        let min: i8 = i8::MIN;
        // Test upper bound.
        input = max;
        check_eq!(max as i32 + 1, m.call(), c"max + 1 == m.Call()");
        check_eq!(min, input, c"min == input");
        // Test lower bound.
        input = min;
        let _cmp = max.wrapping_add(2) as i32 == m.call();
        rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(max + 2) == m.Call()");
        let _cmp = min as i32 + 1 == input as i32;
        rt::check!(_cmp, v8_fatal, c"min + 1 == input");
        // Test all one byte values that are not one byte bounds.
        for i in -127..127i32 {
            input = i as i8;
            let expected: i32 = if i >= 0 { i + 1 } else { max as i32 + (i - min as i32) + 2 };
            let _cmp = expected as i8 as i32 == m.call();
            rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(expected) == m.Call()");
            check_eq!((i + 1) as i8, input, c"static_cast<IntType>(i + 1) == input");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTest),
    pub delete: unsafe fn(*mut RunLoadStoreTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTest),
    pub setup: unsafe fn(*mut RunLoadStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_VTABLE: rt::Const<(rt::VTable<RunLoadStoreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunLoadStoreTestVtable {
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

rt::forward!(RunLoadStoreTest as InitBuffer<f64>: init_buffer(&self, buffer: Ptr<f64>, length: usize, type_: MachineType) = Self::init_buffer::<f64>);
rt::forward!(RunLoadStoreTest as InitBuffer<f32>: init_buffer(&self, buffer: Ptr<f32>, length: usize, type_: MachineType) = Self::init_buffer::<f32>);
rt::forward!(RunLoadStoreTest as InitBuffer<i32>: init_buffer(&self, buffer: Ptr<i32>, length: usize, type_: MachineType) = Self::init_buffer::<i32>);
rt::forward!(RunLoadStoreTest as InitBuffer<isize>: init_buffer(&self, buffer: Ptr<isize>, length: usize, type_: MachineType) = Self::init_buffer::<isize>);
rt::forward!(RunLoadStoreTest as InitBuffer<i16>: init_buffer(&self, buffer: Ptr<i16>, length: usize, type_: MachineType) = Self::init_buffer::<i16>);
rt::forward!(RunLoadStoreTest as InitBuffer<i8>: init_buffer(&self, buffer: Ptr<i8>, length: usize, type_: MachineType) = Self::init_buffer::<i8>);
rt::forward!(RunLoadStoreTest as InitBuffer<u32>: init_buffer(&self, buffer: Ptr<u32>, length: usize, type_: MachineType) = Self::init_buffer::<u32>);
rt::forward!(RunLoadStoreTest as InitBuffer<u16>: init_buffer(&self, buffer: Ptr<u16>, length: usize, type_: MachineType) = Self::init_buffer::<u16>);
rt::forward!(RunLoadStoreTest as InitBuffer<TaggedHeapObject>: init_buffer(&self, buffer: Ptr<TaggedHeapObject>, length: usize, type_: MachineType) = Self::init_buffer::<TaggedHeapObject>);
rt::forward!(RunLoadStoreTest as InitBuffer<TaggedObject>: init_buffer(&self, buffer: Ptr<TaggedObject>, length: usize, type_: MachineType) = Self::init_buffer::<TaggedObject>);
rt::forward!(RunLoadStoreTest as InitBuffer<Ptr<rt::c_void>>: init_buffer(&self, buffer: Ptr<Ptr<rt::c_void>>, length: usize, type_: MachineType) = Self::init_buffer::<Ptr<rt::c_void>>);
rt::forward!(RunLoadStoreTest as InitBuffer<TaggedSmi>: init_buffer(&self, buffer: Ptr<TaggedSmi>, length: usize, type_: MachineType) = Self::init_buffer_smi);

pub trait Construct: Sized {
    unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>);
}

pub trait Return: Sized {
    unsafe fn return_(&self, input: Ptr<Node>);
}

pub trait Call<ReturnType>: Sized {
    unsafe fn call(&self) -> ReturnType;
}

pub trait CheckEq: Sized {
    unsafe fn check_eq(in_value: Self, out_value: Self);
}

pub trait InitBuffer<CType>: Sized {
    unsafe fn init_buffer(&self, buffer: Ptr<CType>, length: usize, type_: MachineType);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadInt32Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadInt32Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadInt32Test {
    pub unsafe fn test_body(&self) { self.run_load_int32(TestAlignment::Aligned); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunLoadInt32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    540,
                ))
                .0,
            ),
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".p(),
                540,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".p(),
                540,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadInt32Test>(
                    TestFactoryImpl::<RunLoadStoreTestRunLoadInt32Test>::new_run_load_store_test_run_load_int32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunLoadStoreTestRunLoadInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadInt32TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadInt32Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadInt32Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadInt32Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadInt32Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadInt32Test),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadInt32TestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadInt32Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadInt32Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadInt32Test {
    pub unsafe fn test_body(&self) { self.run_load_int32(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_int32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 544)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 544), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 544), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadInt32Test>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadInt32Test>::new_run_load_store_test_run_unaligned_load_int32_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadInt32TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32Test),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadInt32TestVtable {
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
pub struct RunLoadStoreTestRunLoadInt32OffsetTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadInt32OffsetTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadInt32OffsetTest {
    pub unsafe fn test_body(&self) { self.run_load_int32_offset(TestAlignment::Aligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_int32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadInt32Offset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 548), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadInt32OffsetTest>(TestFactoryImpl::<RunLoadStoreTestRunLoadInt32OffsetTest>::new_run_load_store_test_run_load_int32_offset_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadInt32OffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadInt32OffsetTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadInt32OffsetTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadInt32OffsetTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadInt32OffsetTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadInt32OffsetTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadInt32OffsetTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadInt32OffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadInt32OffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadInt32OffsetTestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadInt32OffsetTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadInt32OffsetTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadInt32OffsetTest {
    pub unsafe fn test_body(&self) { self.run_load_int32_offset(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_int32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadInt32Offset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 552)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 552), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 552), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadInt32OffsetTest>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadInt32OffsetTest>::new_run_load_store_test_run_unaligned_load_int32_offset_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadInt32OffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadInt32OffsetTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32OffsetTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32OffsetTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32OffsetTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32OffsetTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32OffsetTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadInt32OffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadInt32OffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadInt32OffsetTestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreFloat32OffsetTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreFloat32OffsetTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreFloat32OffsetTest {
    pub unsafe fn test_body(&self) { self.run_load_store_float32_offset(TestAlignment::Aligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_float32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadStoreFloat32Offset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 556), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreFloat32OffsetTest>(TestFactoryImpl::<RunLoadStoreTestRunLoadStoreFloat32OffsetTest>::new_run_load_store_test_run_load_store_float32_offset_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadStoreFloat32OffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT32_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreFloat32OffsetTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat32OffsetTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat32OffsetTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat32OffsetTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat32OffsetTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat32OffsetTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat32OffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT32_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreFloat32OffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreFloat32OffsetTestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest {
    pub unsafe fn test_body(&self) { self.run_load_store_float32_offset(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_float32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreFloat32Offset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 560)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 560), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 560), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest>::new_run_load_store_test_run_unaligned_load_store_float32_offset_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT32_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT32_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreFloat64OffsetTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreFloat64OffsetTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreFloat64OffsetTest {
    pub unsafe fn test_body(&self) { self.run_load_store_float64_offset(TestAlignment::Aligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_float64_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadStoreFloat64Offset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 564)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 564), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 564), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreFloat64OffsetTest>(TestFactoryImpl::<RunLoadStoreTestRunLoadStoreFloat64OffsetTest>::new_run_load_store_test_run_load_store_float64_offset_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadStoreFloat64OffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT64_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreFloat64OffsetTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat64OffsetTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat64OffsetTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat64OffsetTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat64OffsetTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat64OffsetTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreFloat64OffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT64_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreFloat64OffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreFloat64OffsetTestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest {
    pub unsafe fn test_body(&self) { self.run_load_store_float64_offset(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_float64_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreFloat64Offset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 568)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 568), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 568), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest>::new_run_load_store_test_run_unaligned_load_store_float64_offset_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT64_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT64_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTestVtable {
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
pub struct RunLoadStoreTestRunLoadImmIndexTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadImmIndexTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadImmIndexTest {
    pub unsafe fn test_body(&self) {
        self.run_load_imm_index::<i8>(MachineType::Int8(), TestAlignment::Aligned);
        self.run_load_imm_index_u8(MachineType::Uint8(), TestAlignment::Aligned);
        self.run_load_imm_index::<i16>(MachineType::Int16(), TestAlignment::Aligned);
        self.run_load_imm_index::<u16>(MachineType::Uint16(), TestAlignment::Aligned);
        self.run_load_imm_index::<i32>(MachineType::Int32(), TestAlignment::Aligned);
        self.run_load_imm_index::<u32>(MachineType::Uint32(), TestAlignment::Aligned);
        self.run_load_imm_index::<Ptr<rt::c_void>>(MachineType::Pointer(), TestAlignment::Aligned);
        self.run_load_imm_index_tagged::<TaggedSmi>(MachineType::TaggedSigned(), TestAlignment::Aligned);
        self.run_load_imm_index_tagged::<TaggedHeapObject>(MachineType::TaggedPointer(), TestAlignment::Aligned);
        self.run_load_imm_index_tagged::<TaggedObject>(MachineType::AnyTagged(), TestAlignment::Aligned);
        self.run_load_imm_index::<f32>(MachineType::Float32(), TestAlignment::Aligned);
        self.run_load_imm_index::<f64>(MachineType::Float64(), TestAlignment::Aligned);
        self.run_load_imm_index::<isize>(MachineType::Int64(), TestAlignment::Aligned);
        // TODO(titzer): test various indexing modes.
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_IMM_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_imm_index_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_IMM_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadImmIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 572)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 572), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 572), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadImmIndexTest>(TestFactoryImpl::<RunLoadStoreTestRunLoadImmIndexTest>::new_run_load_store_test_run_load_imm_index_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadImmIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_IMM_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadImmIndexTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadImmIndexTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadImmIndexTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadImmIndexTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadImmIndexTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadImmIndexTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadImmIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_IMM_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadImmIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadImmIndexTestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadImmIndexTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadImmIndexTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadImmIndexTest {
    pub unsafe fn test_body(&self) {
        self.run_load_imm_index::<i16>(MachineType::Int16(), TestAlignment::Unaligned);
        self.run_load_imm_index::<u16>(MachineType::Uint16(), TestAlignment::Unaligned);
        self.run_load_imm_index::<i32>(MachineType::Int32(), TestAlignment::Unaligned);
        self.run_load_imm_index::<u32>(MachineType::Uint32(), TestAlignment::Unaligned);
        self.run_load_imm_index::<Ptr<rt::c_void>>(MachineType::Pointer(), TestAlignment::Unaligned);
        self.run_load_imm_index::<f32>(MachineType::Float32(), TestAlignment::Unaligned);
        self.run_load_imm_index::<f64>(MachineType::Float64(), TestAlignment::Unaligned);
        self.run_load_imm_index::<isize>(MachineType::Int64(), TestAlignment::Unaligned);
        // TODO(titzer): test various indexing modes.
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_IMM_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_imm_index_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_IMM_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadImmIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 594)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 594), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 594), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadImmIndexTest>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadImmIndexTest>::new_run_load_store_test_run_unaligned_load_imm_index_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadImmIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_IMM_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadImmIndexTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadImmIndexTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadImmIndexTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadImmIndexTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadImmIndexTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadImmIndexTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadImmIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_IMM_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadImmIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadImmIndexTestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreTest {
    pub unsafe fn test_body(&self) {
        self.run_load_store_i8(MachineType::Int8(), TestAlignment::Aligned);
        self.run_load_store_u8(MachineType::Uint8(), TestAlignment::Aligned);
        self.run_load_store_i16(MachineType::Int16(), TestAlignment::Aligned);
        self.run_load_store_u16(MachineType::Uint16(), TestAlignment::Aligned);
        self.run_load_store_i32(MachineType::Int32(), TestAlignment::Aligned);
        self.run_load_store_u32(MachineType::Uint32(), TestAlignment::Aligned);
        self.run_load_store_void(MachineType::Pointer(), TestAlignment::Aligned);
        self.run_load_store::<TaggedSmi>(MachineType::TaggedSigned(), TestAlignment::Aligned);
        self.run_load_store::<TaggedHeapObject>(MachineType::TaggedPointer(), TestAlignment::Aligned);
        self.run_load_store::<TaggedObject>(MachineType::AnyTagged(), TestAlignment::Aligned);
        self.run_load_store_f32(MachineType::Float32(), TestAlignment::Aligned);
        self.run_load_store_f64(MachineType::Float64(), TestAlignment::Aligned);
        self.run_load_store_isize(MachineType::Int64(), TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunLoadStore".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    608,
                ))
                .0,
            ),
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".p(),
                608,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".p(),
                608,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreTest>(
                    TestFactoryImpl::<RunLoadStoreTestRunLoadStoreTest>::new_run_load_store_test_run_load_store_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunLoadStoreTestRunLoadStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreTestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreTest {
    pub unsafe fn test_body(&self) {
        self.run_load_store_i16(MachineType::Int16(), TestAlignment::Unaligned);
        self.run_load_store_u16(MachineType::Uint16(), TestAlignment::Unaligned);
        self.run_load_store_i32(MachineType::Int32(), TestAlignment::Unaligned);
        self.run_load_store_u32(MachineType::Uint32(), TestAlignment::Unaligned);
        self.run_load_store_void(MachineType::Pointer(), TestAlignment::Unaligned);
        self.run_load_store_f32(MachineType::Float32(), TestAlignment::Unaligned);
        self.run_load_store_f64(MachineType::Float64(), TestAlignment::Unaligned);
        self.run_load_store_isize(MachineType::Int64(), TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 629)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 629), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 629), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTest>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreTest>::new_run_load_store_test_run_unaligned_load_store_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreTestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest {
    pub unsafe fn test_body(&self) {
        self.run_unaligned_load_store_unaligned_access_i16(MachineType::Int16());
        self.run_unaligned_load_store_unaligned_access_u16(MachineType::Uint16());
        self.run_unaligned_load_store_unaligned_access_i32(MachineType::Int32());
        self.run_unaligned_load_store_unaligned_access_u32(MachineType::Uint32());
        self.run_unaligned_load_store_unaligned_access_void(MachineType::Pointer());
        self.run_unaligned_load_store_unaligned_access_f32(MachineType::Float32());
        self.run_unaligned_load_store_unaligned_access_f64(MachineType::Float64());
        self.run_unaligned_load_store_unaligned_access_isize(MachineType::Int64());
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_UNALIGNED_ACCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_unaligned_access_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_UNALIGNED_ACCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreUnalignedAccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 642)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 642), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 642), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest>::new_run_load_store_test_run_unaligned_load_store_unaligned_access_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_UNALIGNED_ACCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_UNALIGNED_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreSignExtend32Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreSignExtend32Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreSignExtend32Test {
    pub unsafe fn test_body(&self) { self.run_load_store_sign_extend32(TestAlignment::Aligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_sign_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadStoreSignExtend32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 655)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 655), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 655), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreSignExtend32Test>(TestFactoryImpl::<RunLoadStoreTestRunLoadStoreSignExtend32Test>::new_run_load_store_test_run_load_store_sign_extend32_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadStoreSignExtend32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreSignExtend32TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend32Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend32Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend32Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend32Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend32Test),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreSignExtend32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreSignExtend32TestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test {
    pub unsafe fn test_body(&self) { self.run_load_store_sign_extend32(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_sign_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreSignExtend32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 659)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 659), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 659), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test>::new_run_load_store_test_run_unaligned_load_store_sign_extend32_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreSignExtend32TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreSignExtend32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreSignExtend32TestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreZeroExtend32Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreZeroExtend32Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreZeroExtend32Test {
    pub unsafe fn test_body(&self) { self.run_load_store_zero_extend32(TestAlignment::Aligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_zero_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadStoreZeroExtend32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 663)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 663), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 663), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend32Test>(TestFactoryImpl::<RunLoadStoreTestRunLoadStoreZeroExtend32Test>::new_run_load_store_test_run_load_store_zero_extend32_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadStoreZeroExtend32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreZeroExtend32TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend32Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend32Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend32Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend32Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend32Test),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreZeroExtend32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreZeroExtend32TestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test {
    pub unsafe fn test_body(&self) { self.run_load_store_zero_extend32(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_zero_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreZeroExtend32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 667)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 667), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 667), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test>::new_run_load_store_test_run_unaligned_load_store_zero_extend32_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32TestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreSignExtend64Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreSignExtend64Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreSignExtend64Test {
    pub unsafe fn test_body(&self) { self.run_load_store_sign_extend64(TestAlignment::Aligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_sign_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadStoreSignExtend64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 673)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 673), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 673), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreSignExtend64Test>(TestFactoryImpl::<RunLoadStoreTestRunLoadStoreSignExtend64Test>::new_run_load_store_test_run_load_store_sign_extend64_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadStoreSignExtend64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreSignExtend64TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend64Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend64Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend64Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend64Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend64Test),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreSignExtend64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreSignExtend64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreSignExtend64TestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test {
    pub unsafe fn test_body(&self) { self.run_load_store_sign_extend64(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_sign_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreSignExtend64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 677)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 677), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 677), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test>::new_run_load_store_test_run_unaligned_load_store_sign_extend64_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreSignExtend64TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreSignExtend64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreSignExtend64TestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreZeroExtend64Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreZeroExtend64Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreZeroExtend64Test {
    pub unsafe fn test_body(&self) { self.run_load_store_zero_extend64(TestAlignment::Aligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_zero_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadStoreZeroExtend64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 681)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 681), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 681), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend64Test>(TestFactoryImpl::<RunLoadStoreTestRunLoadStoreZeroExtend64Test>::new_run_load_store_test_run_load_store_zero_extend64_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadStoreZeroExtend64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreZeroExtend64TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend64Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend64Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend64Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend64Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend64Test),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreZeroExtend64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreZeroExtend64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreZeroExtend64TestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test {
    pub unsafe fn test_body(&self) { self.run_load_store_zero_extend64(TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_zero_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreZeroExtend64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 685)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 685), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 685), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test>::new_run_load_store_test_run_unaligned_load_store_zero_extend64_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64TestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64TestVtable {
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
pub struct RunLoadStoreTestRunLoadStoreTruncationTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunLoadStoreTruncationTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunLoadStoreTruncationTest {
    pub unsafe fn test_body(&self) {
        self.load_store_truncation_i8(MachineType::Int8(), TestAlignment::Aligned);
        self.load_store_truncation_i16(MachineType::Int16(), TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TRUNCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_truncation_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TRUNCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunLoadStoreTruncation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 691)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 691), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 691), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunLoadStoreTruncationTest>(TestFactoryImpl::<RunLoadStoreTestRunLoadStoreTruncationTest>::new_run_load_store_test_run_load_store_truncation_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunLoadStoreTruncationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TRUNCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreTruncationTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTruncationTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTruncationTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTruncationTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTruncationTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTruncationTest),
    pub setup: unsafe fn(*mut RunLoadStoreTestRunLoadStoreTruncationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TRUNCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunLoadStoreTruncationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreTruncationTestVtable {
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
pub struct RunLoadStoreTestRunUnalignedLoadStoreTruncationTest {
    pub base: RunLoadStoreTest,
}

rt::derives!(RunLoadStoreTestRunUnalignedLoadStoreTruncationTest, base: RunLoadStoreTest);

impl RunLoadStoreTestRunUnalignedLoadStoreTruncationTest {
    pub unsafe fn test_body(&self) { self.load_store_truncation_i16(MachineType::Int16(), TestAlignment::Unaligned); }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TRUNCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_truncation_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TRUNCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunLoadStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnalignedLoadStoreTruncation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 696)).0), get_type_id_run_load_store_test(), SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 696), SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-load-store-unittest.cc".p(), 696), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTruncationTest>(TestFactoryImpl::<RunLoadStoreTestRunUnalignedLoadStoreTruncationTest>::new_run_load_store_test_run_unaligned_load_store_truncation_test())).0).release().cast())
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreTruncationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunLoadStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TRUNCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunLoadStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreTruncationTestVtable {
    pub destroy: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTruncationTest),
    pub delete: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTruncationTest),
    pub set_up: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTruncationTest),
    pub tear_down: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTruncationTest),
    pub test_body: unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTruncationTest),
    pub setup:
        unsafe fn(*mut RunLoadStoreTestRunUnalignedLoadStoreTruncationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TRUNCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunLoadStoreTestRunUnalignedLoadStoreTruncationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreTruncationTestVtable {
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
