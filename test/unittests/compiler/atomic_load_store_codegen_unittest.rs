// Copyright 2021 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/atomic-load-store-codegen-unittest.cc

use crate::src::base::logging::check_eq;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "tests")]
use crate::test_::common::value_helper::ValueHelper;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrAtomicLoadStoreCodegenTestAcquireLoadIntegerTest,
    UniquePtrAtomicLoadStoreCodegenTestAcquireLoadTaggedTest,
    UniquePtrAtomicLoadStoreCodegenTestReleaseStoreIntegerTest,
    UniquePtrAtomicLoadStoreCodegenTestReleaseStoreTaggedTest,
    UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadIntegerTest, UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadTaggedTest,
    UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreIntegerTest,
    UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreTaggedTest,
};
#[cfg(feature = "unittests")]
use crate::test_::common::call_tester::CallHelper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::codegen_tester::{BufferedRawMachineAssemblerTester, RawMachineAssemblerTester};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_i16, cmp_eq_impl_i8_i8};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_atomic_load_store_codegen_test;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::New;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{cmp_eq_impl_7, cmp_eq_impl_8, cmp_eq_impl_i32, cmp_eq_impl_usize, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{TAGGED_SIZE, ZAP_VALUE};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::globals::MemoryAccessKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::machine_operator::{AtomicLoadParameters, AtomicStoreParameters};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::Node;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::logging::cmp_eq_impl_u8_u8;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::Object;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi};
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::memcopy::mem_copy;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn init_buffer<T: Copy>(this: *mut Self, buffer: *mut T, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<T>().wrapping_mul(length);
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happening during load.
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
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
    pub unsafe fn atomic_load_tagged<T: Copy, T_2: Copy>(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder)
    where
        BufferedRawMachineAssemblerTester<T>: rt::Destroy + Construct,
        T: New + CheckEq,
        Self: InitBuffer<T, T_2>,
    {
        let num_elems: i32 = 16;
        rt::local!(buffer, [T; 16]);
        rt::construct_array(buffer as *mut T, rt::len(buffer), |e_1| *e_1 = <T as New>::new());
        <Self as InitBuffer<T, T_2>>::init_buffer(this, buffer as *mut T, num_elems as usize, type_);
        for i in 0..num_elems {
            rt::object!(
                BufferedRawMachineAssemblerTester<T>,
                m = <BufferedRawMachineAssemblerTester<T> as Construct>::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let mut base_pointer = &raw mut (*buffer)[0];
            base_pointer = base_pointer;
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                base_pointer as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                (i as usize * size_of::<T>()) as isize,
            );
            let params = AtomicLoadParameters::new(type_, order, MemoryAccessKind::Normal);
            let load: *mut Node = if TAGGED_SIZE == 8 {
                RawMachineAssembler::atomic_load64(&raw mut (*m).base.base_raw_machine_assembler, params, base, index)
            } else {
                RawMachineAssembler::change_int32_to_int_ptr(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    RawMachineAssembler::atomic_load(
                        &raw mut (*m).base.base_raw_machine_assembler,
                        params,
                        base,
                        index,
                    ),
                )
            };
            BufferedRawMachineAssemblerTester::<T>::return_(m, load);
            <T as CheckEq>::check_eq(
                *(buffer as *mut T).offset(i as isize),
                BufferedRawMachineAssemblerTester::<T>::call_2(m),
            );
        }
    }

    #[inline]
    pub unsafe fn atomic_store_tagged<T: Copy, T_2: Copy>(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder)
    where
        T: New + CmpNeImpl<*const T> + CheckEq + CmpEqImpl<*const T>,
        Self: InitBuffer<T, T_2>,
    {
        // This tests that tagged values are correctly transferred by atomic loads
        // and stores from in_buffer to out_buffer. For each particular element in
        // in_buffer, it is copied to a different index in out_buffer, and all other
        // indices are zapped, to test instructions of the correct width are
        // emitted.

        let num_elems: i32 = 16;
        rt::local!(in_buffer, [T; 16]);
        rt::construct_array(in_buffer as *mut T, rt::len(in_buffer), |e_1| *e_1 = <T as New>::new());
        rt::local!(out_buffer, [T; 16]);
        rt::construct_array(out_buffer as *mut T, rt::len(out_buffer), |e_2| *e_2 = <T as New>::new());
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = <T as New>::new();
        mem_copy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<T>());
        <Self as InitBuffer<T, T_2>>::init_buffer(this, in_buffer as *mut T, num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let ok: i32 = 0x29000 + x;
            let in_base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                in_buffer as *mut rt::c_void,
            );
            let in_index = RawMachineAssembler::int_ptr_constant(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                (x as usize * size_of::<T>() + offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::int_ptr_constant(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                (y as usize * size_of::<T>() + offset as usize) as isize,
            );
            let load_params = AtomicLoadParameters::new(type_, order, MemoryAccessKind::Normal);
            let store_params = AtomicStoreParameters::new(
                type_.representation(),
                WriteBarrierKind::NoWriteBarrier,
                order,
                MemoryAccessKind::Normal,
            );
            let load: *mut Node;
            if TAGGED_SIZE == 4 {
                load = RawMachineAssembler::atomic_load(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::atomic_store(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    store_params,
                    out_base,
                    out_index,
                    load,
                );
            } else {
                load = RawMachineAssembler::atomic_load64(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::atomic_store64(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    store_params,
                    out_base,
                    out_index,
                    load,
                    std::ptr::null_mut::<Node>(),
                );
            }
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ok),
            );
            for z in 0..num_elems {
                *(out_buffer as *mut T).offset(z as isize) = zap_value;
            }
            let _cmp = <T as CmpNeImpl<*const T>>::cmp_ne_impl(
                *(in_buffer as *mut T).offset(x as isize),
                *(out_buffer as *mut T).offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            <T as CheckEq>::check_eq(
                *(in_buffer as *mut T).offset(x as isize),
                *(out_buffer as *mut T).offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp =
                        <T as CmpEqImpl<*const T>>::cmp_eq_impl(zap_value, *(out_buffer as *mut T).offset(z as isize));
                    rt::check!(_cmp, v8_fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_VTABLE: rt::Const<(rt::VTable<AtomicLoadStoreCodegenTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicLoadStoreCodegenTestVtable {
            destroy: AtomicLoadStoreCodegenTest::destroy,
            delete: |p0| unsafe {
                AtomicLoadStoreCodegenTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
rt::forward!(AtomicLoadStoreCodegenTest as InitBuffer<TaggedHeapObject, HeapObject>: init_buffer(this: *mut Self, buffer: *mut TaggedHeapObject, length: usize, type_: MachineType) = Self::init_buffer::<TaggedHeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(AtomicLoadStoreCodegenTest as InitBuffer<TaggedObject, Object>: init_buffer(this: *mut Self, buffer: *mut TaggedObject, length: usize, type_: MachineType) = Self::init_buffer::<TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(AtomicLoadStoreCodegenTest as InitBuffer<TaggedSmi, Smi>: init_buffer(this: *mut Self, buffer: *mut TaggedSmi, length: usize, type_: MachineType) = Self::init_buffer_smi);

#[cfg(feature = "unittests")]
pub trait InitBuffer<T, T_2>: Sized {
    unsafe fn init_buffer(this: *mut AtomicLoadStoreCodegenTest, buffer: *mut T, length: usize, type_: MachineType);
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone);
}

pub trait CheckEq: Sized {
    unsafe fn check_eq(in_value: Self, out_value: Self);
}

pub trait CmpEqImpl<Lhs>: Sized {
    unsafe fn cmp_eq_impl(lhs: Self, rhs: Self) -> bool;
}

pub trait CmpNeImpl<Lhs>: Sized {
    unsafe fn cmp_ne_impl(lhs: Self, rhs: Self) -> bool;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestAcquireLoadIntegerTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadIntegerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<i8>::construct_i8(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i8>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<i8>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Int8(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i8>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<i8>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i8>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<i8>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_i8_i8(i, CallHelper::<i8>::call_2(m as *mut CallHelper<i8>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<u8>::construct_u8(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<u8>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<u8>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Uint8(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u8>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<u8>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u8>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<u8>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_u8_u8(i, CallHelper::<u8>::call_2(m as *mut CallHelper<u8>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<i16>::construct_i16(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i16>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<i16>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Int16(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i16>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<i16>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i16>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<i16>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_i16(i, CallHelper::<i16>::call_2(m as *mut CallHelper<i16>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<u16>::construct_u16(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<u16>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<u16>, _, _>(m), 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint16(),
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u16>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<u16>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u16>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<u16>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_7(i, CallHelper::<u16>::call_2(m as *mut CallHelper<u16>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Int32(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<i32>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<i32>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_i32(i, CallHelper::<i32>::call(m as *mut CallHelper<i32>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<u32>::construct_u32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<u32>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<u32>, _, _>(m), 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint32(),
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u32>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<u32>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u32>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<u32>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_8(i, CallHelper::<u32>::call(m as *mut CallHelper<u32>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<usize>::construct_usize(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<usize>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<usize>, _, _>(m), 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint64(),
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<usize>, _, _>(m),
                    RawMachineAssembler::atomic_load64(
                        rt::base_after::<CallHelper<usize>, _, _>(m),
                        params,
                        base,
                        index,
                    ),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<usize>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<usize>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint64_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_usize(i, CallHelper::<usize>::call_2(m as *mut CallHelper<usize>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AcquireLoadInteger".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 215)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 215), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 215), UniquePtrAtomicLoadStoreCodegenTestAcquireLoadIntegerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestAcquireLoadIntegerTest>, UniquePtrAtomicLoadStoreCodegenTestAcquireLoadIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestAcquireLoadIntegerTest>::new_atomic_load_store_codegen_test_acquire_load_integer_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadIntegerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_INTEGER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestAcquireLoadIntegerTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadIntegerTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadIntegerTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadIntegerTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadIntegerTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadIntegerTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadIntegerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_INTEGER_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestAcquireLoadIntegerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestAcquireLoadIntegerTestVtable {
        destroy: AtomicLoadStoreCodegenTestAcquireLoadIntegerTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestAcquireLoadIntegerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestAcquireLoadIntegerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<i8>::construct_i8(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i8>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<i8>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Int8(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i8>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<i8>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i8>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<i8>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_i8_i8(i, CallHelper::<i8>::call_2(m as *mut CallHelper<i8>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<u8>::construct_u8(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<u8>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<u8>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Uint8(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u8>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<u8>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u8>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<u8>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_u8_u8(i, CallHelper::<u8>::call_2(m as *mut CallHelper<u8>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<i16>::construct_i16(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i16>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<i16>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Int16(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i16>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<i16>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i16>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<i16>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_i16(i, CallHelper::<i16>::call_2(m as *mut CallHelper<i16>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<u16>::construct_u16(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<u16>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<u16>, _, _>(m), 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint16(),
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u16>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<u16>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u16>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<u16>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_7(i, CallHelper::<u16>::call_2(m as *mut CallHelper<u16>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
            let params =
                AtomicLoadParameters::new(MachineType::Int32(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<i32>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<i32>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_i32(i, CallHelper::<i32>::call(m as *mut CallHelper<i32>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<u32>::construct_u32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<u32>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<u32>, _, _>(m), 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint32(),
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u32>, _, _>(m),
                    RawMachineAssembler::atomic_load64(rt::base_after::<CallHelper<u32>, _, _>(m), params, base, index),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<u32>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<u32>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_8(i, CallHelper::<u32>::call(m as *mut CallHelper<u32>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            rt::object!(
                m = RawMachineAssemblerTester::<usize>::construct_usize(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let base = RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<usize>, _, _>(m),
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(rt::base_after::<CallHelper<usize>, _, _>(m), 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint64(),
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<usize>, _, _>(m),
                    RawMachineAssembler::atomic_load64(
                        rt::base_after::<CallHelper<usize>, _, _>(m),
                        params,
                        base,
                        index,
                    ),
                );
            } else {
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<usize>, _, _>(m),
                    RawMachineAssembler::atomic_load(rt::base_after::<CallHelper<usize>, _, _>(m), params, base, index),
                );
            }
            let range = ValueHelper::uint64_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = cmp_eq_impl_usize(i, CallHelper::<usize>::call_2(m as *mut CallHelper<usize>));
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_INTEGER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_load_integer_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_INTEGER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SeqCstLoadInteger".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 234)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 234), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 234), UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadIntegerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest>, UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest>::new_atomic_load_store_codegen_test_seq_cst_load_integer_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_INTEGER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstLoadIntegerTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_INTEGER_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestSeqCstLoadIntegerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstLoadIntegerTestVtable {
        destroy: AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestAcquireLoadTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        AtomicLoadStoreCodegenTest::atomic_load_tagged::<TaggedSmi, Smi>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::ACQ_REL,
        );
        AtomicLoadStoreCodegenTest::atomic_load_tagged::<TaggedHeapObject, HeapObject>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::ACQ_REL,
        );
        AtomicLoadStoreCodegenTest::atomic_load_tagged::<TaggedObject, Object>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::ACQ_REL,
        );
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_acquire_load_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_TAGGED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AcquireLoadTagged".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 253)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 253), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 253), UniquePtrAtomicLoadStoreCodegenTestAcquireLoadTaggedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestAcquireLoadTaggedTest>, UniquePtrAtomicLoadStoreCodegenTestAcquireLoadTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestAcquireLoadTaggedTest>::new_atomic_load_store_codegen_test_acquire_load_tagged_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_TAGGED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestAcquireLoadTaggedTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadTaggedTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadTaggedTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadTaggedTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadTaggedTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadTaggedTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestAcquireLoadTaggedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestAcquireLoadTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestAcquireLoadTaggedTestVtable {
        destroy: AtomicLoadStoreCodegenTestAcquireLoadTaggedTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestAcquireLoadTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestAcquireLoadTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        AtomicLoadStoreCodegenTest::atomic_load_tagged::<TaggedSmi, Smi>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::SEQ_CST,
        );
        AtomicLoadStoreCodegenTest::atomic_load_tagged::<TaggedHeapObject, HeapObject>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::SEQ_CST,
        );
        AtomicLoadStoreCodegenTest::atomic_load_tagged::<TaggedObject, Object>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::SEQ_CST,
        );
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_load_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_TAGGED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SeqCstLoadTagged".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 262)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 262), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 262), UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadTaggedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest>, UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest>::new_atomic_load_store_codegen_test_seq_cst_load_tagged_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_TAGGED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstLoadTaggedTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestSeqCstLoadTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstLoadTaggedTestVtable {
        destroy: AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestReleaseStoreIntegerTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreIntegerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int8()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<i8>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_i8_i8(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            buffer[0] = 255;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint8()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<u8>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_u8_u8(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int16()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<i16>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_i16(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            buffer[0] = 65535;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint16()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<u16>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_7(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int32()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<i32>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_i32(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            buffer[0] = u32::MAX;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint32()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<u32>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_8(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            buffer[0] = usize::MAX;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint64()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint64().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<usize>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_usize(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_INTEGER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_release_store_integer_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_INTEGER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReleaseStoreInteger".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 298)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 298), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 298), UniquePtrAtomicLoadStoreCodegenTestReleaseStoreIntegerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestReleaseStoreIntegerTest>, UniquePtrAtomicLoadStoreCodegenTestReleaseStoreIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestReleaseStoreIntegerTest>::new_atomic_load_store_codegen_test_release_store_integer_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreIntegerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_INTEGER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestReleaseStoreIntegerTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreIntegerTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreIntegerTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreIntegerTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreIntegerTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreIntegerTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreIntegerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_INTEGER_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestReleaseStoreIntegerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestReleaseStoreIntegerTestVtable {
        destroy: AtomicLoadStoreCodegenTestReleaseStoreIntegerTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestReleaseStoreIntegerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestReleaseStoreIntegerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int8()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<i8>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_i8_i8(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            buffer[0] = 255;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint8()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<u8>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_u8_u8(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int16()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<i16>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_i16(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            buffer[0] = 65535;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint16()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<u16>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_7(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int32()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<i32>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_i32(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            buffer[0] = u32::MAX;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint32()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<u32>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_8(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            buffer[0] = usize::MAX;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Uint64()
                )
            );
            let value = BufferedRawMachineAssemblerTester::<i32>::parameter(m, 0);
            let base = RawMachineAssembler::pointer_constant(
                &raw mut (*m).base.base_raw_machine_assembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::int_ptr_constant(&raw mut (*m).base.base_raw_machine_assembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint64().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::atomic_store64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::atomic_store(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let ok: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::return_i32(
                m,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, ok),
            );
            let range = ValueHelper::uint64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = cmp_eq_impl_i32(ok, BufferedRawMachineAssemblerTester::<i32>::call::<usize>(m, i));
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = cmp_eq_impl_usize(i, buffer[0]);
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_INTEGER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_store_integer_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_INTEGER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SeqCstStoreInteger".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 317)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 317), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 317), UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreIntegerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest>, UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest>::new_atomic_load_store_codegen_test_seq_cst_store_integer_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_INTEGER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstStoreIntegerTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_INTEGER_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestSeqCstStoreIntegerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstStoreIntegerTestVtable {
        destroy: AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestReleaseStoreTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        AtomicLoadStoreCodegenTest::atomic_store_tagged::<TaggedSmi, Smi>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::ACQ_REL,
        );
        AtomicLoadStoreCodegenTest::atomic_store_tagged::<TaggedHeapObject, HeapObject>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::ACQ_REL,
        );
        AtomicLoadStoreCodegenTest::atomic_store_tagged::<TaggedObject, Object>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::ACQ_REL,
        );
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_release_store_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_TAGGED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReleaseStoreTagged".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 336)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 336), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 336), UniquePtrAtomicLoadStoreCodegenTestReleaseStoreTaggedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestReleaseStoreTaggedTest>, UniquePtrAtomicLoadStoreCodegenTestReleaseStoreTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestReleaseStoreTaggedTest>::new_atomic_load_store_codegen_test_release_store_tagged_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_TAGGED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestReleaseStoreTaggedTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreTaggedTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreTaggedTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreTaggedTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreTaggedTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreTaggedTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestReleaseStoreTaggedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestReleaseStoreTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestReleaseStoreTaggedTestVtable {
        destroy: AtomicLoadStoreCodegenTestReleaseStoreTaggedTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestReleaseStoreTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestReleaseStoreTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        AtomicLoadStoreCodegenTest::atomic_store_tagged::<TaggedSmi, Smi>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::SEQ_CST,
        );
        AtomicLoadStoreCodegenTest::atomic_store_tagged::<TaggedHeapObject, HeapObject>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::SEQ_CST,
        );
        AtomicLoadStoreCodegenTest::atomic_store_tagged::<TaggedObject, Object>(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::SEQ_CST,
        );
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_store_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_TAGGED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SeqCstStoreTagged".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 345)).0, get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 345), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(), 345), UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreTaggedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest>, UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest>::new_atomic_load_store_codegen_test_seq_cst_store_tagged_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AtomicLoadStoreCodegenTest::construct(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) = rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_TAGGED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AtomicLoadStoreCodegenTest::destroy(this as *mut AtomicLoadStoreCodegenTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstStoreTaggedTestVtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest),
    pub set_up: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest),
    pub tear_down: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest),
    pub test_body: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest),
    pub setup: unsafe fn(*mut AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTestSeqCstStoreTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstStoreTaggedTestVtable {
        destroy: AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest::destroy,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
