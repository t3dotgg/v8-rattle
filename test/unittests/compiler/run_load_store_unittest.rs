// Copyright 2016 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/run-load-store-unittest.cc

use crate::experimental::redline::fast::scope::New;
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
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    CmpEqImpl, CmpEqImpl_3, CmpNeImpl, check_eq, check_eq_2, check_eq_3, check_ne, check_ne_4, cmp_eq_impl,
    cmp_eq_impl_2, cmp_eq_impl_i8, cmp_eq_impl_void, cmp_ne_impl_i8, cmp_ne_impl_ptr_2, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::overflowing_math::{add_with_wraparound, mul_with_wraparound_i32};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, ZAP_VALUE};
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::{cmp_eq_impl_isize_isize, cmp_ne_impl_u16};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::utils::memcopy::mem_copy;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_f64};
use crate::test_::common::value_helper::{ValueHelper, check_double_eq};
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_i32, cmp_ne_impl_isize};
use crate::test_::unittests::compiler::codegen_tester;
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, Call, CheckEq, Construct, Construct_2, RawMachineAssemblerTesterVtable, Return,
};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_i16, cmp_eq_impl_i32_i16, cmp_eq_impl_i8_i32, cmp_eq_impl_i8_i8, cmp_ne_impl_f32, cmp_ne_impl_f64,
    cmp_ne_impl_i16, cmp_ne_impl_u8,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_load_store_test;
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

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestAlignment {
    Aligned,
    Unaligned,
}

// This is America!

pub unsafe fn compute_offset(real_address: *mut rt::c_void, offset: i32) -> *mut u8 {
    (real_address as usize).wrapping_sub(offset as usize) as *mut u8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl RunLoadStoreTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const RUN_LOAD_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run_load_int32(this: *mut Self, t: TestAlignment) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let mut p1: i32 = 0; // loads directly from this location.
        if matches!(t, TestAlignment::Aligned) {
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::load_from_pointer(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut p1 as *mut rt::c_void,
                    MachineType::Int32(),
                    0,
                ),
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::unaligned_load_from_pointer(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut p1 as *mut rt::c_void,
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
            check_eq!(p1, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"p1 == m.Call()");
        }
    }

    #[inline]
    pub unsafe fn run_load_int32_offset(this: *mut Self, t: TestAlignment) {
        let mut p1: i32 = 0; // loads directly from this location.
        let mut offsets: [i32; 10] = [-2000000, -100, -101, 1, 3, 7, 120, 2000, 2000000000, 0xFF];
        let mut i: usize = 0;
        while i < arraysize!(offsets) {
            {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let offset = *(&raw mut offsets as *mut i32).add(i);
                let pointer = compute_offset(&raw mut p1 as *mut rt::c_void, offset);
                // generate load [#base + #index]
                if matches!(t, TestAlignment::Aligned) {
                    RawMachineAssembler::return_(
                        &raw mut (*m).base_raw_machine_assembler,
                        RawMachineAssembler::load_from_pointer(
                            &raw mut (*m).base_raw_machine_assembler,
                            pointer as *mut rt::c_void,
                            MachineType::Int32(),
                            offset,
                        ),
                    );
                } else if matches!(t, TestAlignment::Unaligned) {
                    RawMachineAssembler::return_(
                        &raw mut (*m).base_raw_machine_assembler,
                        RawMachineAssembler::unaligned_load_from_pointer(
                            &raw mut (*m).base_raw_machine_assembler,
                            pointer as *mut rt::c_void,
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
                    check_eq!(p1, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"p1 == m.Call()");
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn run_load_store_float32_offset(this: *mut Self, t: TestAlignment) {
        let mut p1: f32 = 0.0; // loads directly from this location.
        let mut p2: f32 = 0.0; // and stores directly into this location.
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let magic = add_with_wraparound(0x2342AABB, mul_with_wraparound_i32(i, 3));
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let offset = i;
            let from = compute_offset(&raw mut p1 as *mut rt::c_void, offset);
            let to = compute_offset(&raw mut p2 as *mut rt::c_void, offset);
            // generate load [#base + #index]
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineType::Float32(),
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineRepresentation::Float32,
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        to as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineType::Float32(),
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineRepresentation::Float32,
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        to as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                    load,
                );
            } else {
                unreachable!();
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, magic),
            );
            let range_2 = ValueHelper::float32_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                p1 = j;
                p2 = j - 5.0;
                check_eq!(magic, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"magic == m.Call()");
                check_double_eq!(p1 as f64, p2 as f64, c"DoubleWrapper(p1) == DoubleWrapper(p2)");
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_float64_offset(this: *mut Self, t: TestAlignment) {
        let mut p1: f64 = 0.0; // loads directly from this location.
        let mut p2: f64 = 0.0; // and stores directly into this location.
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let magic = add_with_wraparound(0x2342AABB, mul_with_wraparound_i32(i, 3));
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let offset = i;
            let from = compute_offset(&raw mut p1 as *mut rt::c_void, offset);
            let to = compute_offset(&raw mut p2 as *mut rt::c_void, offset);
            // generate load [#base + #index]
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineType::Float64(),
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineRepresentation::Float64,
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        to as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineType::Float64(),
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        from as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    MachineRepresentation::Float64,
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base_raw_machine_assembler,
                        to as *mut rt::c_void,
                    ),
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, offset as isize),
                    load,
                );
            } else {
                unreachable!();
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, magic),
            );
            let range_2 = ValueHelper::float64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                p1 = j;
                p2 = j - 5.0;
                check_eq!(magic, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"magic == m.Call()");
                check_double_eq!(p1, p2, c"DoubleWrapper(p1) == DoubleWrapper(p2)");
            }
        }
    }

    /// Initializes the buffer with some raw data respecting requested
    /// representation of the values.
    #[inline]
    pub unsafe fn init_buffer<CType: Copy>(this: *mut Self, buffer: *mut CType, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<CType>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..buffer_size {
                *raw.add(i) = (i.wrapping_add(buffer_size) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let smi_view = buffer.add(0) as *mut TaggedSmi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                buffer_size,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_imm_index<CType: Copy>(this: *mut Self, type_: MachineType, t: TestAlignment)
    where
        BufferedRawMachineAssemblerTester<CType>: rt::Destroy + Construct + Return + Call<CType>,
        Self: InitBuffer<CType>,
        CType: CmpEqImpl<CType>,
    {
        let num_elems: i32 = 16;
        rt::local!(buffer, [CType; 16]);
        <Self as InitBuffer<CType>>::init_buffer(this, buffer as *mut CType, num_elems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..num_elems {
                rt::object!(
                    BufferedRawMachineAssemblerTester<CType>,
                    m =
                        <BufferedRawMachineAssemblerTester<CType> as Construct>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let mut base_pointer = compute_offset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<CType>() as i32),
                ) as *mut CType;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::int32_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    (offset + i).wrapping_mul(size_of::<CType>() as i32),
                );
                if matches!(t, TestAlignment::Aligned) {
                    <BufferedRawMachineAssemblerTester<CType> as Return>::return_(
                        m,
                        RawMachineAssembler::load_with_index(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if matches!(t, TestAlignment::Unaligned) {
                    <BufferedRawMachineAssemblerTester<CType> as Return>::return_(
                        m,
                        RawMachineAssembler::unaligned_load(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    unreachable!();
                }
                codegen_tester::check_eq::<CType>(
                    *(buffer as *mut CType).offset(i as isize),
                    <BufferedRawMachineAssemblerTester<CType> as Call<CType>>::call(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn run_load_imm_index_tagged<CType: Copy>(this: *mut Self, type_: MachineType, t: TestAlignment)
    where
        BufferedRawMachineAssemblerTester<CType>: rt::Destroy + Construct_2,
        CType: New + CheckEq,
        Self: InitBuffer<CType>,
    {
        let num_elems: i32 = 16;
        rt::local!(buffer, [CType; 16]);
        rt::construct_array(buffer as *mut CType, rt::len(buffer), |e_1| *e_1 = <CType as New>::new());
        <Self as InitBuffer<CType>>::init_buffer(this, buffer as *mut CType, num_elems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..num_elems {
                rt::object!(
                    BufferedRawMachineAssemblerTester<CType>,
                    m =
                        <BufferedRawMachineAssemblerTester<CType> as Construct_2>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let mut base_pointer = compute_offset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<CType>() as i32),
                ) as *mut CType;
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::int32_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    (offset + i).wrapping_mul(size_of::<CType>() as i32),
                );
                if matches!(t, TestAlignment::Aligned) {
                    BufferedRawMachineAssemblerTester::<CType>::return_(
                        m,
                        RawMachineAssembler::load_with_index(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if matches!(t, TestAlignment::Unaligned) {
                    BufferedRawMachineAssemblerTester::<CType>::return_(
                        m,
                        RawMachineAssembler::unaligned_load(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    unreachable!();
                }
                <CType as CheckEq>::check_eq(
                    *(buffer as *mut CType).offset(i as isize),
                    BufferedRawMachineAssemblerTester::<CType>::call_2(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn run_load_store<CType: Copy>(this: *mut Self, type_: MachineType, t: TestAlignment)
    where
        CType: New + CmpNeImpl<*const CType> + CheckEq + CmpEqImpl_3<*const CType>,
        Self: InitBuffer<CType>,
    {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [CType; 16]);
        rt::construct_array(in_buffer as *mut CType, rt::len(in_buffer), |e_1| *e_1 = <CType as New>::new());
        rt::local!(out_buffer, [CType; 16]);
        rt::construct_array(out_buffer as *mut CType, rt::len(out_buffer), |e_2| *e_2 = <CType as New>::new());
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = <CType as New>::new();
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<CType>());
        <Self as InitBuffer<CType>>::init_buffer(this, in_buffer as *mut CType, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<CType>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<CType>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut CType).offset(z as isize) = zap_value;
            }
            let _cmp = <CType as CmpNeImpl<*const CType>>::cmp_ne_impl(
                *(in_buffer as *mut CType).offset(x as isize),
                *(out_buffer as *mut CType).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            <CType as CheckEq>::check_eq(
                *(in_buffer as *mut CType).offset(x as isize),
                *(out_buffer as *mut CType).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = <CType as CmpEqImpl_3<*const CType>>::cmp_eq_impl(
                        zap_value,
                        *(out_buffer as *mut CType).offset(z as isize),
                    );
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn init_buffer_i8(this: *mut Self, buffer: *mut i8, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<i8>() * length;
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..buffer_size {
                *raw.add(i) = (i.wrapping_add(buffer_size) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let smi_view = buffer.add(0) as *mut TaggedSmi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                buffer_size,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn init_buffer_u8(this: *mut Self, buffer: *mut u8, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<u8>() * length;
        if !type_.IsTagged() {
            let raw = buffer;
            for i in 0..buffer_size {
                *raw.add(i) = (i.wrapping_add(buffer_size) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let smi_view = buffer.add(0) as *mut TaggedSmi;
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                buffer_size,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn init_buffer_smi(this: *mut Self, buffer: *mut TaggedSmi, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<TaggedSmi>().wrapping_mul(length);
        if !type_.IsTagged() {
            let raw = buffer as *mut u8;
            for i in 0..buffer_size {
                *raw.add(i) = (i.wrapping_add(buffer_size) ^ 0xAA) as u8;
            }
            return;
        }
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happenning during load.
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let smi_view = buffer.add(0);
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                buffer_size,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_imm_index_u8(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(buffer, [u8; 16]);
        Self::init_buffer_u8(this, buffer as *mut u8, num_elems as usize, type_);
        // Test with various large and small offsets.
        let mut offset: i32 = -1;
        while offset <= 200000 {
            for i in 0..num_elems {
                rt::object!(
                    m =
                        BufferedRawMachineAssemblerTester::<u8>::construct_u8(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let mut base_pointer = compute_offset(
                    &raw mut (*buffer)[0] as *mut rt::c_void,
                    offset.wrapping_mul(size_of::<u8>() as i32),
                );
                if type_.IsTagged() {
                    // When pointer compression is enabled then we need to access only
                    // the lower 32-bit of the tagged value while the buffer contains
                    // full 64-bit values.
                    base_pointer = base_pointer;
                }
                let base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    base_pointer as *mut rt::c_void,
                );
                let index = RawMachineAssembler::int32_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    (offset + i).wrapping_mul(size_of::<u8>() as i32),
                );
                if matches!(t, TestAlignment::Aligned) {
                    BufferedRawMachineAssemblerTester::<u8>::return_u8(
                        m,
                        RawMachineAssembler::load_with_index(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else if matches!(t, TestAlignment::Unaligned) {
                    BufferedRawMachineAssemblerTester::<u8>::return_u8(
                        m,
                        RawMachineAssembler::unaligned_load(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            type_,
                            base,
                            index,
                        ),
                    );
                } else {
                    unreachable!();
                }
                codegen_tester::check_eq::<u8>(
                    *(buffer as *mut u8).offset(i as isize),
                    BufferedRawMachineAssemblerTester::<u8>::call_u8(m),
                );
            }
            offset = offset.wrapping_mul(-5);
        }
    }

    #[inline]
    pub unsafe fn run_load_store_f64(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [f64; 16]);
        rt::local!(out_buffer, [f64; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = 0.0f64;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        Self::init_buffer::<f64>(this, in_buffer as *mut f64, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<f64>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<f64>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut f64).offset(z as isize) = zap_value;
            }
            let _cmp = cmp_ne_impl_f64(
                *(in_buffer as *mut f64).offset(x as isize),
                *(out_buffer as *mut f64).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<f64>(
                *(in_buffer as *mut f64).offset(x as isize),
                *(out_buffer as *mut f64).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl_f64(zap_value, *(out_buffer as *mut f64).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_f32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [f32; 16]);
        rt::local!(out_buffer, [f32; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = 0.0f32;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        Self::init_buffer::<f32>(this, in_buffer as *mut f32, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<f32>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<f32>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut f32).offset(z as isize) = zap_value;
            }
            let _cmp = cmp_ne_impl_f32(
                *(in_buffer as *mut f32).offset(x as isize),
                *(out_buffer as *mut f32).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<f32>(
                *(in_buffer as *mut f32).offset(x as isize),
                *(out_buffer as *mut f32).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl_f32(zap_value, *(out_buffer as *mut f32).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_i32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [i32; 16]);
        rt::local!(out_buffer, [i32; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: i32 = 0;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        Self::init_buffer::<i32>(this, in_buffer as *mut i32, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<i32>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<i32>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut i32).offset(z as isize) = zap_value;
            }
            check_ne!(
                *(in_buffer as *mut i32).offset(x as isize),
                *(out_buffer as *mut i32).offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<i32>(
                *(in_buffer as *mut i32).offset(x as isize),
                *(out_buffer as *mut i32).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    check_eq!(zap_value, *(out_buffer as *mut i32).offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_isize(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [isize; 16]);
        rt::local!(out_buffer, [isize; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: isize = 0;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        Self::init_buffer::<isize>(this, in_buffer as *mut isize, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<isize>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<isize>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut isize).offset(z as isize) = zap_value;
            }
            let _cmp = cmp_ne_impl_isize(
                *(in_buffer as *mut isize).offset(x as isize),
                *(out_buffer as *mut isize).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<isize>(
                *(in_buffer as *mut isize).offset(x as isize),
                *(out_buffer as *mut isize).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl_isize_isize(zap_value, *(out_buffer as *mut isize).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_i16(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [i16; 16]);
        rt::local!(out_buffer, [i16; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: i16 = 0;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i16>());
        Self::init_buffer::<i16>(this, in_buffer as *mut i16, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<i16>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<i16>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut i16).offset(z as isize) = zap_value;
            }
            let _cmp = cmp_ne_impl_i16(
                *(in_buffer as *mut i16).offset(x as isize),
                *(out_buffer as *mut i16).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<i16>(
                *(in_buffer as *mut i16).offset(x as isize),
                *(out_buffer as *mut i16).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl_i16(zap_value, *(out_buffer as *mut i16).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_i8(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [i8; 16]);
        rt::local!(out_buffer, [i8; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: i8 = 0;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i8>());
        Self::init_buffer_i8(this, in_buffer as *mut i8, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<i8>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<i8>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut i8).offset(z as isize) = zap_value;
            }
            let _cmp =
                cmp_ne_impl_i8(*(in_buffer as *mut i8).offset(x as isize), *(out_buffer as *mut i8).offset(y as isize));
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<i8>(
                *(in_buffer as *mut i8).offset(x as isize),
                *(out_buffer as *mut i8).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl_i8_i8(zap_value, *(out_buffer as *mut i8).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_u8(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: u8 = 0;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u8>());
        Self::init_buffer_u8(this, in_buffer as *mut u8, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<u8>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<u8>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut u8).offset(z as isize) = zap_value;
            }
            let _cmp =
                cmp_ne_impl_u8(*(in_buffer as *mut u8).offset(x as isize), *(out_buffer as *mut u8).offset(y as isize));
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<u8>(
                *(in_buffer as *mut u8).offset(x as isize),
                *(out_buffer as *mut u8).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl_2(zap_value, *(out_buffer as *mut u8).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_u32(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [u32; 16]);
        rt::local!(out_buffer, [u32; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: u32 = 0;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        Self::init_buffer::<u32>(this, in_buffer as *mut u32, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<u32>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<u32>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut u32).offset(z as isize) = zap_value;
            }
            check_ne_4!(
                *(in_buffer as *mut u32).offset(x as isize),
                *(out_buffer as *mut u32).offset(y as isize),
                c"in_buffer[x] != out_buffer[y]"
            );
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<u32>(
                *(in_buffer as *mut u32).offset(x as isize),
                *(out_buffer as *mut u32).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    check_eq_2!(zap_value, *(out_buffer as *mut u32).offset(z as isize), c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_u16(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [u16; 16]);
        rt::local!(out_buffer, [u16; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value: u16 = 0;
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u16>());
        Self::init_buffer::<u16>(this, in_buffer as *mut u16, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<u16>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<u16>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut u16).offset(z as isize) = zap_value;
            }
            let _cmp = cmp_ne_impl_u16(
                *(in_buffer as *mut u16).offset(x as isize),
                *(out_buffer as *mut u16).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<u16>(
                *(in_buffer as *mut u16).offset(x as isize),
                *(out_buffer as *mut u16).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl(zap_value, *(out_buffer as *mut u16).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_void(this: *mut Self, type_: MachineType, t: TestAlignment) {
        let num_elems: i32 = 16;
        rt::local!(in_buffer, [*mut rt::c_void; 16]);
        rt::local!(out_buffer, [*mut rt::c_void; 16]);
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = std::ptr::null_mut::<rt::c_void>();
        mem_copy(
            &raw mut zap_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<*mut rt::c_void>(),
        );
        Self::init_buffer::<*mut rt::c_void>(this, in_buffer as *mut *mut rt::c_void, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (x as usize * size_of::<*mut rt::c_void>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base_raw_machine_assembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base_raw_machine_assembler,
                (y as usize * size_of::<*mut rt::c_void>() + offset as usize) as isize,
            );
            if matches!(t, TestAlignment::Aligned) {
                let load = RawMachineAssembler::load_with_index(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::store_node(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                    WriteBarrierKind::NoWriteBarrier,
                );
            } else if matches!(t, TestAlignment::Unaligned) {
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
            }
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut *mut rt::c_void).offset(z as isize) = zap_value;
            }
            let _cmp = cmp_ne_impl_ptr_2::<rt::c_void>(
                *(in_buffer as *mut *mut rt::c_void).offset(x as isize),
                *(out_buffer as *mut *mut rt::c_void).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            codegen_tester::check_eq::<*mut rt::c_void>(
                *(in_buffer as *mut *mut rt::c_void).offset(x as isize),
                *(out_buffer as *mut *mut rt::c_void).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp = cmp_eq_impl_void(zap_value, *(out_buffer as *mut *mut rt::c_void).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_f64(this: *mut Self, type_: MachineType) {
        let mut in_ = 0.0f64;
        let mut out = 0.0f64;
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        Self::init_buffer::<f64>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<f64>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<f64>(),
            );
            for y in 0..size_of::<f64>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<f64>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<f64>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_f32(this: *mut Self, type_: MachineType) {
        let mut in_ = 0.0f32;
        let mut out = 0.0f32;
        rt::local!(in_buffer, [u8; 8]);
        rt::local!(out_buffer, [u8; 8]);
        Self::init_buffer::<f32>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<f32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<f32>(),
            );
            for y in 0..size_of::<f32>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<f32>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<f32>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_i32(this: *mut Self, type_: MachineType) {
        let mut in_: i32 = 0;
        let mut out: i32 = 0;
        rt::local!(in_buffer, [u8; 8]);
        rt::local!(out_buffer, [u8; 8]);
        Self::init_buffer::<i32>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<i32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<i32>(),
            );
            for y in 0..size_of::<i32>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<i32>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<i32>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_isize(this: *mut Self, type_: MachineType) {
        let mut in_: isize = 0;
        let mut out: isize = 0;
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        Self::init_buffer::<isize>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<isize>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<isize>(),
            );
            for y in 0..size_of::<isize>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<isize>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<isize>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_i16(this: *mut Self, type_: MachineType) {
        let mut in_: i16 = 0;
        let mut out: i16 = 0;
        let mut in_buffer = rt::room!([u8; 4]);
        let mut out_buffer = rt::room!([u8; 4]);
        Self::init_buffer::<i16>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<i16>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (&raw mut in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<i16>(),
            );
            for y in 0..size_of::<i16>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (&raw mut out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<i16>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<i16>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_u32(this: *mut Self, type_: MachineType) {
        let mut in_: u32 = 0;
        let mut out: u32 = 0;
        rt::local!(in_buffer, [u8; 8]);
        rt::local!(out_buffer, [u8; 8]);
        Self::init_buffer::<u32>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<u32>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<u32>(),
            );
            for y in 0..size_of::<u32>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<u32>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<u32>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_u16(this: *mut Self, type_: MachineType) {
        let mut in_: u16 = 0;
        let mut out: u16 = 0;
        let mut in_buffer = rt::room!([u8; 4]);
        let mut out_buffer = rt::room!([u8; 4]);
        Self::init_buffer::<u16>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<u16>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (&raw mut in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<u16>(),
            );
            for y in 0..size_of::<u16>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (&raw mut out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<u16>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<u16>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_unaligned_load_store_unaligned_access_void(this: *mut Self, type_: MachineType) {
        let mut in_ = std::ptr::null_mut::<rt::c_void>();
        let mut out = std::ptr::null_mut::<rt::c_void>();
        rt::local!(in_buffer, [u8; 16]);
        rt::local!(out_buffer, [u8; 16]);
        Self::init_buffer::<*mut rt::c_void>(this, &raw mut in_, 1, type_);
        for x in 0..size_of::<*mut rt::c_void>() as i32 {
            // Direct write to &in_buffer[x] may cause unaligned access in C++ code so
            // we use mem_copy() to handle that.
            mem_copy(
                (in_buffer as *mut u8).offset(x as isize) as *mut rt::c_void,
                &raw mut in_ as *const rt::c_void,
                size_of::<*mut rt::c_void>(),
            );
            for y in 0..size_of::<*mut rt::c_void>() as i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let ok: i32 = 0x29000 + x;
                let in_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    in_buffer as *mut rt::c_void,
                );
                let in_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, x as isize);
                let load = RawMachineAssembler::unaligned_load(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_,
                    in_base,
                    in_index,
                );
                let out_base = RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base_raw_machine_assembler,
                    out_buffer as *mut rt::c_void,
                );
                let out_index =
                    RawMachineAssembler::int_ptr_constant(&raw mut (*m).base_raw_machine_assembler, y as isize);
                RawMachineAssembler::unaligned_store_with_value(
                    &raw mut (*m).base_raw_machine_assembler,
                    type_.representation(),
                    out_base,
                    out_index,
                    load,
                );
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ok),
                );
                check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
                // Direct read of &out_buffer[y] may cause unaligned access in C++ code
                // so we use mem_copy() to handle that.
                mem_copy(
                    &raw mut out as *mut rt::c_void,
                    (out_buffer as *mut u8).offset(y as isize) as *const rt::c_void,
                    size_of::<*mut rt::c_void>(),
                );
                // Mostly same as CHECK_EQ() but customized for compressed tagged
                // values.
                codegen_tester::check_eq::<*mut rt::c_void>(in_, out);
            }
        }
    }

    #[inline]
    pub unsafe fn run_load_store_sign_extend32(this: *mut Self, t: TestAlignment) {
        let mut buffer = rt::room!([i32; 4]);
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let load8 = RawMachineAssembler::load_from_pointer(
            &raw mut (*m).base_raw_machine_assembler,
            &raw mut buffer[0] as *mut rt::c_void,
            MachineType::Int8(),
            0,
        );
        if matches!(t, TestAlignment::Aligned) {
            let load16 = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int16(),
                0,
            );
            let load32 = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int32(),
                0,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[1] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load8,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[2] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load16,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[3] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load32,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let load16 = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int16(),
                0,
            );
            let load32 = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Int32(),
                0,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[1] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load8,
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[2] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load16,
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[3] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load32,
            );
        } else {
            unreachable!();
        }
        RawMachineAssembler::return_(&raw mut (*m).base_raw_machine_assembler, load8);
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            buffer[0] = i;
            let _cmp = cmp_eq_impl_i8((i & 0xFF) as i8, CallHelper::<i32>::call(m as *mut CallHelper<i32>));
            rt::check!(_cmp, v8_fatal, c"static_cast<int8_t>(i & 0xFF) == m.Call()");
            let _cmp = cmp_eq_impl_i8((i & 0xFF) as i8, buffer[1]);
            rt::check!(_cmp, v8_fatal, c"static_cast<int8_t>(i & 0xFF) == buffer[1]");
            let _cmp = cmp_eq_impl_i32_i16((i & 0xFFFF) as i16, buffer[2]);
            rt::check!(_cmp, v8_fatal, c"static_cast<int16_t>(i & 0xFFFF) == buffer[2]");
            check_eq!(i, buffer[3], c"i == buffer[3]");
        }
    }

    #[inline]
    pub unsafe fn run_load_store_zero_extend32(this: *mut Self, t: TestAlignment) {
        let mut buffer = rt::room!([u32; 4]);
        rt::object!(m = RawMachineAssemblerTesterVtable::<u32>::construct_u32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let load8 = RawMachineAssembler::load_from_pointer(
            &raw mut (*m).base_raw_machine_assembler,
            &raw mut buffer[0] as *mut rt::c_void,
            MachineType::Uint8(),
            0,
        );
        if matches!(t, TestAlignment::Aligned) {
            let load16 = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[1] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load8,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[2] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load16,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[3] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load32,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let load16 = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[1] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load8,
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[2] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load16,
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut buffer[3] as *mut rt::c_void,
                MachineRepresentation::Word32,
                load32,
            );
        }
        RawMachineAssembler::return_(&raw mut (*m).base_raw_machine_assembler, load8);
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            buffer[0] = i;
            check_eq_2!(i & 0xFF, CallHelper::<u32>::call(m as *mut CallHelper<u32>), c"(i & 0xFF) == m.Call()");
            check_eq_2!(i & 0xFF, buffer[1], c"(i & 0xFF) == buffer[1]");
            check_eq_2!(i & 0xFFFF, buffer[2], c"(i & 0xFFFF) == buffer[2]");
            check_eq_2!(i, buffer[3], c"i == buffer[3]");
        }
    }

    #[inline]
    pub unsafe fn run_load_store_sign_extend64(this: *mut Self, t: TestAlignment) {
        // TODO(titzer): sign extension of loads to 64-bit.
    }

    #[inline]
    pub unsafe fn run_load_store_zero_extend64(this: *mut Self, t: TestAlignment) {
        if SYSTEM_POINTER_SIZE < 8 {
            return;
        }
        rt::local!(buffer, [usize; 5]);
        rt::object!(m = RawMachineAssemblerTesterVtable::<usize>::construct_usize(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let load8 = RawMachineAssembler::load_from_pointer(
            &raw mut (*m).base_raw_machine_assembler,
            &raw mut (*buffer)[0] as *mut rt::c_void,
            MachineType::Uint8(),
            0,
        );
        if matches!(t, TestAlignment::Aligned) {
            let load16 = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            let load64 = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint64(),
                0,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[1] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load8,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[2] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load16,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[3] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load32,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[4] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load64,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let load16 = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint16(),
                0,
            );
            let load32 = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint32(),
                0,
            );
            let load64 = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[0] as *mut rt::c_void,
                MachineType::Uint64(),
                0,
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[1] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load8,
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[2] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load16,
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[3] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load32,
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut (*buffer)[4] as *mut rt::c_void,
                MachineRepresentation::Word64,
                load64,
            );
        } else {
            unreachable!();
        }
        RawMachineAssembler::return_(&raw mut (*m).base_raw_machine_assembler, load8);
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            (*buffer)[0] = i;
            check_eq_3!(i & 0xFF, CallHelper::<usize>::call_2(m as *mut CallHelper<usize>), c"(i & 0xFF) == m.Call()");
            check_eq_3!(i & 0xFF, (*buffer)[1], c"(i & 0xFF) == buffer[1]");
            check_eq_3!(i & 0xFFFF, (*buffer)[2], c"(i & 0xFFFF) == buffer[2]");
            check_eq_3!(i & 0xFFFFFFFF, (*buffer)[3], c"(i & 0xFFFFFFFF) == buffer[3]");
            check_eq_3!(i, (*buffer)[4], c"i == buffer[4]");
        }
    }

    #[inline]
    pub unsafe fn load_store_truncation_i16(this: *mut Self, representation: MachineType, t: TestAlignment) {
        let mut input: i16 = 0;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let ap1: *mut Node;
        if matches!(t, TestAlignment::Aligned) {
            let a = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation,
                0,
            );
            ap1 = RawMachineAssembler::int32_add(
                &raw mut (*m).base_raw_machine_assembler,
                a,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 1),
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation.representation(),
                ap1,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let a = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation,
                0,
            );
            ap1 = RawMachineAssembler::int32_add(
                &raw mut (*m).base_raw_machine_assembler,
                a,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 1),
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation.representation(),
                ap1,
            );
        } else {
            unreachable!();
        }
        RawMachineAssembler::return_(&raw mut (*m).base_raw_machine_assembler, ap1);
        let max: i16 = i16::MAX;
        let min: i16 = i16::MIN;
        // Test upper bound.
        input = max;
        check_eq!(max as i32 + 1, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"max + 1 == m.Call()");
        let _cmp = cmp_eq_impl_i16(min, input);
        rt::check!(_cmp, v8_fatal, c"min == input");
        // Test lower bound.
        input = min;
        let _cmp = cmp_eq_impl_i32_i16(max.wrapping_add(2), CallHelper::<i32>::call(m as *mut CallHelper<i32>));
        rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(max + 2) == m.Call()");
        let _cmp = cmp_eq_impl_i32(min as i32 + 1, input);
        rt::check!(_cmp, v8_fatal, c"min + 1 == input");
        // Test all one byte values that are not one byte bounds.
        for i in -127..127i32 {
            input = i as i16;
            let expected: i32 = if i >= 0 { i + 1 } else { max as i32 + (i - min as i32) + 2 };
            let _cmp = cmp_eq_impl_i32_i16(expected as i16, CallHelper::<i32>::call(m as *mut CallHelper<i32>));
            rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(expected) == m.Call()");
            let _cmp = cmp_eq_impl_i16((i + 1) as i16, input);
            rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(i + 1) == input");
        }
    }

    #[inline]
    pub unsafe fn load_store_truncation_i8(this: *mut Self, representation: MachineType, t: TestAlignment) {
        let mut input: i8 = 0;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let ap1: *mut Node;
        if matches!(t, TestAlignment::Aligned) {
            let a = RawMachineAssembler::load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation,
                0,
            );
            ap1 = RawMachineAssembler::int32_add(
                &raw mut (*m).base_raw_machine_assembler,
                a,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 1),
            );
            RawMachineAssembler::store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation.representation(),
                ap1,
            );
        } else if matches!(t, TestAlignment::Unaligned) {
            let a = RawMachineAssembler::unaligned_load_from_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation,
                0,
            );
            ap1 = RawMachineAssembler::int32_add(
                &raw mut (*m).base_raw_machine_assembler,
                a,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 1),
            );
            RawMachineAssembler::unaligned_store_to_pointer(
                &raw mut (*m).base_raw_machine_assembler,
                &raw mut input as *mut rt::c_void,
                representation.representation(),
                ap1,
            );
        } else {
            unreachable!();
        }
        RawMachineAssembler::return_(&raw mut (*m).base_raw_machine_assembler, ap1);
        let max: i8 = i8::MAX;
        let min: i8 = i8::MIN;
        // Test upper bound.
        input = max;
        check_eq!(max as i32 + 1, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"max + 1 == m.Call()");
        let _cmp = cmp_eq_impl_i8_i8(min, input);
        rt::check!(_cmp, v8_fatal, c"min == input");
        // Test lower bound.
        input = min;
        let _cmp = cmp_eq_impl_i8(max.wrapping_add(2), CallHelper::<i32>::call(m as *mut CallHelper<i32>));
        rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(max + 2) == m.Call()");
        let _cmp = cmp_eq_impl_i8_i32(min as i32 + 1, input);
        rt::check!(_cmp, v8_fatal, c"min + 1 == input");
        // Test all one byte values that are not one byte bounds.
        for i in -127..127i32 {
            input = i as i8;
            let expected: i32 = if i >= 0 { i + 1 } else { max as i32 + (i - min as i32) + 2 };
            let _cmp = cmp_eq_impl_i8(expected as i8, CallHelper::<i32>::call(m as *mut CallHelper<i32>));
            rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(expected) == m.Call()");
            let _cmp = cmp_eq_impl_i8_i8((i + 1) as i8, input);
            rt::check!(_cmp, v8_fatal, c"static_cast<IntType>(i + 1) == input");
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
        type_info: std::ptr::null(),
        slots: RunLoadStoreTestVtable {
            destroy: RunLoadStoreTest::destroy,
            delete: |p0| unsafe {
                RunLoadStoreTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub trait InitBuffer<CType>: Sized {
    unsafe fn init_buffer(this: *mut RunLoadStoreTest, buffer: *mut CType, length: usize, type_: MachineType);
}

impl InitBuffer<f64> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut f64, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<f64>(this, buffer, length, type_)
    }
}

impl InitBuffer<f32> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut f32, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<f32>(this, buffer, length, type_)
    }
}

impl InitBuffer<i32> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut i32, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<i32>(this, buffer, length, type_)
    }
}

impl InitBuffer<isize> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut isize, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<isize>(this, buffer, length, type_)
    }
}

impl InitBuffer<i16> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut i16, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<i16>(this, buffer, length, type_)
    }
}

impl InitBuffer<u32> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut u32, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<u32>(this, buffer, length, type_)
    }
}

impl InitBuffer<u16> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut u16, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<u16>(this, buffer, length, type_)
    }
}

impl InitBuffer<TaggedHeapObject> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut TaggedHeapObject, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<TaggedHeapObject>(this, buffer, length, type_)
    }
}

impl InitBuffer<TaggedObject> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut TaggedObject, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<TaggedObject>(this, buffer, length, type_)
    }
}

impl InitBuffer<*mut rt::c_void> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut *mut rt::c_void, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer::<*mut rt::c_void>(this, buffer, length, type_)
    }
}

impl InitBuffer<i8> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut i8, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer_i8(this, buffer, length, type_)
    }
}

impl InitBuffer<TaggedSmi> for RunLoadStoreTest {
    #[inline(always)]
    unsafe fn init_buffer(this: *mut Self, buffer: *mut TaggedSmi, length: usize, type_: MachineType) {
        RunLoadStoreTest::init_buffer_smi(this, buffer, length, type_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadInt32Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_int32(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                540,
            ),
            UniquePtrRunLoadStoreTestRunLoadInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadInt32Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadInt32Test>::new_run_load_store_test_run_load_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadInt32TestVtable {
        destroy: RunLoadStoreTestRunLoadInt32Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadInt32Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_int32(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_int32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                544,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadInt32Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadInt32Test>::new_run_load_store_test_run_unaligned_load_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadInt32TestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadInt32Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadInt32OffsetTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadInt32OffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_int32_offset(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_int32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadInt32OffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadInt32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunLoadStoreTestRunLoadInt32OffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadInt32OffsetTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadInt32OffsetTest>::new_run_load_store_test_run_load_int32_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadInt32OffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_INT32_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadInt32OffsetTestVtable {
        destroy: RunLoadStoreTestRunLoadInt32OffsetTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadInt32OffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadInt32OffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadInt32OffsetTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadInt32OffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_int32_offset(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_int32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadInt32OffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadInt32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    552,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                552,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                552,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadInt32OffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadInt32OffsetTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadInt32OffsetTest>::new_run_load_store_test_run_unaligned_load_int32_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadInt32OffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_INT32_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadInt32OffsetTestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadInt32OffsetTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadInt32OffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadInt32OffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreFloat32OffsetTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreFloat32OffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_float32_offset(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_float32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreFloat32OffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStoreFloat32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                556,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreFloat32OffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreFloat32OffsetTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreFloat32OffsetTest>::new_run_load_store_test_run_load_store_float32_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreFloat32OffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT32_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreFloat32OffsetTestVtable {
        destroy: RunLoadStoreTestRunLoadStoreFloat32OffsetTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreFloat32OffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreFloat32OffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_float32_offset(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_float32_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT32_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreFloat32Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                560,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest>::new_run_load_store_test_run_unaligned_load_store_float32_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT32_OFFSET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreFloat32OffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreFloat64OffsetTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreFloat64OffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_float64_offset(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_float64_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreFloat64OffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStoreFloat64Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    564,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                564,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreFloat64OffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreFloat64OffsetTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreFloat64OffsetTest>::new_run_load_store_test_run_load_store_float64_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreFloat64OffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_FLOAT64_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreFloat64OffsetTestVtable {
        destroy: RunLoadStoreTestRunLoadStoreFloat64OffsetTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreFloat64OffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreFloat64OffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_float64_offset(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_float64_offset_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT64_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreFloat64Offset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    568,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                568,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest>::new_run_load_store_test_run_unaligned_load_store_float64_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_FLOAT64_OFFSET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreFloat64OffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadImmIndexTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadImmIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_imm_index::<i8>(
            this as *mut RunLoadStoreTest,
            MachineType::Int8(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index_u8(
            this as *mut RunLoadStoreTest,
            MachineType::Uint8(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<i16>(
            this as *mut RunLoadStoreTest,
            MachineType::Int16(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<u16>(
            this as *mut RunLoadStoreTest,
            MachineType::Uint16(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<i32>(
            this as *mut RunLoadStoreTest,
            MachineType::Int32(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<u32>(
            this as *mut RunLoadStoreTest,
            MachineType::Uint32(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<*mut rt::c_void>(
            this as *mut RunLoadStoreTest,
            MachineType::Pointer(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index_tagged::<TaggedSmi>(
            this as *mut RunLoadStoreTest,
            MachineType::TaggedSigned(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index_tagged::<TaggedHeapObject>(
            this as *mut RunLoadStoreTest,
            MachineType::TaggedPointer(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index_tagged::<TaggedObject>(
            this as *mut RunLoadStoreTest,
            MachineType::AnyTagged(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<f32>(
            this as *mut RunLoadStoreTest,
            MachineType::Float32(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<f64>(
            this as *mut RunLoadStoreTest,
            MachineType::Float64(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_imm_index::<isize>(
            this as *mut RunLoadStoreTest,
            MachineType::Int64(),
            TestAlignment::Aligned,
        );
        // TODO(titzer): test various indexing modes.
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_IMM_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_imm_index_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_IMM_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadImmIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadImmIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    572,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                572,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                572,
            ),
            UniquePtrRunLoadStoreTestRunLoadImmIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadImmIndexTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadImmIndexTest>::new_run_load_store_test_run_load_imm_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadImmIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_IMM_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadImmIndexTestVtable {
        destroy: RunLoadStoreTestRunLoadImmIndexTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadImmIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadImmIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadImmIndexTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadImmIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_imm_index::<i16>(
            this as *mut RunLoadStoreTest,
            MachineType::Int16(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_imm_index::<u16>(
            this as *mut RunLoadStoreTest,
            MachineType::Uint16(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_imm_index::<i32>(
            this as *mut RunLoadStoreTest,
            MachineType::Int32(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_imm_index::<u32>(
            this as *mut RunLoadStoreTest,
            MachineType::Uint32(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_imm_index::<*mut rt::c_void>(
            this as *mut RunLoadStoreTest,
            MachineType::Pointer(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_imm_index::<f32>(
            this as *mut RunLoadStoreTest,
            MachineType::Float32(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_imm_index::<f64>(
            this as *mut RunLoadStoreTest,
            MachineType::Float64(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_imm_index::<isize>(
            this as *mut RunLoadStoreTest,
            MachineType::Int64(),
            TestAlignment::Unaligned,
        );
        // TODO(titzer): test various indexing modes.
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_IMM_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_imm_index_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_IMM_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadImmIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadImmIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                594,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadImmIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadImmIndexTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadImmIndexTest>::new_run_load_store_test_run_unaligned_load_imm_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadImmIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_IMM_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadImmIndexTestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadImmIndexTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadImmIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadImmIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_i8(this as *mut RunLoadStoreTest, MachineType::Int8(), TestAlignment::Aligned);
        RunLoadStoreTest::run_load_store_u8(
            this as *mut RunLoadStoreTest,
            MachineType::Uint8(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_i16(
            this as *mut RunLoadStoreTest,
            MachineType::Int16(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_u16(
            this as *mut RunLoadStoreTest,
            MachineType::Uint16(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_i32(
            this as *mut RunLoadStoreTest,
            MachineType::Int32(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_u32(
            this as *mut RunLoadStoreTest,
            MachineType::Uint32(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_void(
            this as *mut RunLoadStoreTest,
            MachineType::Pointer(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store::<TaggedSmi>(
            this as *mut RunLoadStoreTest,
            MachineType::TaggedSigned(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store::<TaggedHeapObject>(
            this as *mut RunLoadStoreTest,
            MachineType::TaggedPointer(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store::<TaggedObject>(
            this as *mut RunLoadStoreTest,
            MachineType::AnyTagged(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_f32(
            this as *mut RunLoadStoreTest,
            MachineType::Float32(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_f64(
            this as *mut RunLoadStoreTest,
            MachineType::Float64(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::run_load_store_isize(
            this as *mut RunLoadStoreTest,
            MachineType::Int64(),
            TestAlignment::Aligned,
        );
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    608,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                608,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                608,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreTest>::new_run_load_store_test_run_load_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreTestVtable {
        destroy: RunLoadStoreTestRunLoadStoreTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_i16(
            this as *mut RunLoadStoreTest,
            MachineType::Int16(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_store_u16(
            this as *mut RunLoadStoreTest,
            MachineType::Uint16(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_store_i32(
            this as *mut RunLoadStoreTest,
            MachineType::Int32(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_store_u32(
            this as *mut RunLoadStoreTest,
            MachineType::Uint32(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_store_void(
            this as *mut RunLoadStoreTest,
            MachineType::Pointer(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_store_f32(
            this as *mut RunLoadStoreTest,
            MachineType::Float32(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_store_f64(
            this as *mut RunLoadStoreTest,
            MachineType::Float64(),
            TestAlignment::Unaligned,
        );
        RunLoadStoreTest::run_load_store_isize(
            this as *mut RunLoadStoreTest,
            MachineType::Int64(),
            TestAlignment::Unaligned,
        );
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    629,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                629,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreTest>::new_run_load_store_test_run_unaligned_load_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreTestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_i16(
            this as *mut RunLoadStoreTest,
            MachineType::Int16(),
        );
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_u16(
            this as *mut RunLoadStoreTest,
            MachineType::Uint16(),
        );
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_i32(
            this as *mut RunLoadStoreTest,
            MachineType::Int32(),
        );
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_u32(
            this as *mut RunLoadStoreTest,
            MachineType::Uint32(),
        );
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_void(
            this as *mut RunLoadStoreTest,
            MachineType::Pointer(),
        );
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_f32(
            this as *mut RunLoadStoreTest,
            MachineType::Float32(),
        );
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_f64(
            this as *mut RunLoadStoreTest,
            MachineType::Float64(),
        );
        RunLoadStoreTest::run_unaligned_load_store_unaligned_access_isize(
            this as *mut RunLoadStoreTest,
            MachineType::Int64(),
        );
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_UNALIGNED_ACCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_unaligned_access_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_UNALIGNED_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreUnalignedAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    642,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                642,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                642,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest>::new_run_load_store_test_run_unaligned_load_store_unaligned_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_UNALIGNED_ACCESS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreUnalignedAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreSignExtend32Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreSignExtend32Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_sign_extend32(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_sign_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreSignExtend32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStoreSignExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    655,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                655,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                655,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreSignExtend32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreSignExtend32Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreSignExtend32Test>::new_run_load_store_test_run_load_store_sign_extend32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreSignExtend32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreSignExtend32TestVtable {
        destroy: RunLoadStoreTestRunLoadStoreSignExtend32Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreSignExtend32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreSignExtend32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_sign_extend32(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_sign_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreSignExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    659,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                659,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                659,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test>::new_run_load_store_test_run_unaligned_load_store_sign_extend32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreSignExtend32TestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreSignExtend32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreZeroExtend32Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreZeroExtend32Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_zero_extend32(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_zero_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStoreZeroExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                663,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                663,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreZeroExtend32Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreZeroExtend32Test>::new_run_load_store_test_run_load_store_zero_extend32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreZeroExtend32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreZeroExtend32TestVtable {
        destroy: RunLoadStoreTestRunLoadStoreZeroExtend32Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreZeroExtend32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreZeroExtend32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_zero_extend32(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_zero_extend32_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreZeroExtend32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    667,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                667,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                667,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test>::new_run_load_store_test_run_unaligned_load_store_zero_extend32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32TestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreSignExtend64Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreSignExtend64Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_sign_extend64(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_sign_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreSignExtend64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStoreSignExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    673,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                673,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                673,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreSignExtend64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreSignExtend64Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreSignExtend64Test>::new_run_load_store_test_run_load_store_sign_extend64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreSignExtend64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_SIGN_EXTEND64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreSignExtend64TestVtable {
        destroy: RunLoadStoreTestRunLoadStoreSignExtend64Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreSignExtend64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreSignExtend64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_sign_extend64(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_sign_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreSignExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    677,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                677,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                677,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test>::new_run_load_store_test_run_unaligned_load_store_sign_extend64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_SIGN_EXTEND64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreSignExtend64TestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreSignExtend64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreZeroExtend64Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreZeroExtend64Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_zero_extend64(this as *mut RunLoadStoreTest, TestAlignment::Aligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_zero_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStoreZeroExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    681,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                681,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                681,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreZeroExtend64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreZeroExtend64Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreZeroExtend64Test>::new_run_load_store_test_run_load_store_zero_extend64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreZeroExtend64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_ZERO_EXTEND64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreZeroExtend64TestVtable {
        destroy: RunLoadStoreTestRunLoadStoreZeroExtend64Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreZeroExtend64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreZeroExtend64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::run_load_store_zero_extend64(this as *mut RunLoadStoreTest, TestAlignment::Unaligned);
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_zero_extend64_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreZeroExtend64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                685,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test>::new_run_load_store_test_run_unaligned_load_store_zero_extend64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_ZERO_EXTEND64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64TestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreZeroExtend64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunLoadStoreTruncationTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunLoadStoreTruncationTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::load_store_truncation_i8(
            this as *mut RunLoadStoreTest,
            MachineType::Int8(),
            TestAlignment::Aligned,
        );
        RunLoadStoreTest::load_store_truncation_i16(
            this as *mut RunLoadStoreTest,
            MachineType::Int16(),
            TestAlignment::Aligned,
        );
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TRUNCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_load_store_truncation_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TRUNCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunLoadStoreTruncationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunLoadStoreTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    691,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                691,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                691,
            ),
            UniquePtrRunLoadStoreTestRunLoadStoreTruncationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunLoadStoreTruncationTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunLoadStoreTruncationTest>::new_run_load_store_test_run_load_store_truncation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunLoadStoreTruncationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_LOAD_STORE_TRUNCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunLoadStoreTruncationTestVtable {
        destroy: RunLoadStoreTestRunLoadStoreTruncationTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunLoadStoreTruncationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunLoadStoreTruncationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunLoadStoreTestRunUnalignedLoadStoreTruncationTest {
    pub base: RunLoadStoreTest,
}

impl RunLoadStoreTestRunUnalignedLoadStoreTruncationTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunLoadStoreTest::load_store_truncation_i16(
            this as *mut RunLoadStoreTest,
            MachineType::Int16(),
            TestAlignment::Unaligned,
        );
    }
}

pub static RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TRUNCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_load_store_test_run_unaligned_load_store_truncation_test_test_info() {
    *RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TRUNCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTruncationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunLoadStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnalignedLoadStoreTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    696,
                );
                t_2.live()
            },
            get_type_id_run_load_store_test(),
            SuiteApiResolver::<RunLoadStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                696,
            ),
            SuiteApiResolver::<RunLoadStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-load-store-unittest.cc".as_ptr(),
                696,
            ),
            UniquePtrRunLoadStoreTestRunUnalignedLoadStoreTruncationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunLoadStoreTestRunUnalignedLoadStoreTruncationTest>>(TestFactoryImplVtable::<RunLoadStoreTestRunUnalignedLoadStoreTruncationTest>::new_run_load_store_test_run_unaligned_load_store_truncation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunLoadStoreTestRunUnalignedLoadStoreTruncationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunLoadStoreTest::construct(this as *mut RunLoadStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_LOAD_STORE_TEST_RUN_UNALIGNED_LOAD_STORE_TRUNCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunLoadStoreTest::destroy(this as *mut RunLoadStoreTest); }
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
    type_info: std::ptr::null(),
    slots: RunLoadStoreTestRunUnalignedLoadStoreTruncationTestVtable {
        destroy: RunLoadStoreTestRunUnalignedLoadStoreTruncationTest::destroy,
        delete: |p0| unsafe {
            RunLoadStoreTestRunUnalignedLoadStoreTruncationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunLoadStoreTestRunUnalignedLoadStoreTruncationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
