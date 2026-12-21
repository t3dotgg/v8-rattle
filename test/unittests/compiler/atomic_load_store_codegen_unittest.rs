// Copyright 2021 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/atomic-load-store-codegen-unittest.cc

use crate::src::base::logging::check_eq;
use crate::src::codegen::machine_type::MachineType;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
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
use crate::test_::unittests::compiler::codegen_tester::{BufferedRawMachineAssemblerTester, RawMachineAssemblerTester};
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
use crate::src::base::logging::v8_fatal;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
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
use crate::test_::common::call_tester::CallHelper;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn init_buffer<T: Copy>(&self, buffer: Ptr<T>, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<T>().wrapping_mul(length);
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happening during load.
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
    pub unsafe fn atomic_load_tagged<T_2: Copy, T: Copy>(&self, type_: MachineType, order: AtomicMemoryOrder)
    where
        T: New + CheckEq,
        Self: InitBuffer<T, T_2>,
        BufferedRawMachineAssemblerTester<T>: Construct,
    {
        let num_elems: i32 = 16;
        rt::local!(buffer, [T; 16]);
        rt::construct_array(buffer.cast::<T>(), rt::len(buffer), |e_1| *e_1.m() = <T as New>::new());
        <Self as InitBuffer<T, T_2>>::init_buffer(self, buffer.cast(), num_elems as usize, type_);
        for i in 0..num_elems {
            rt::object!(
                BufferedRawMachineAssemblerTester<T>,
                m = <BufferedRawMachineAssemblerTester<T> as Construct>::construct(self.i_isolate(), self.zone())
            );
            let mut base_pointer = buffer[0].p();
            base_pointer = base_pointer;
            let base = m.base_raw_machine_assembler.pointer_constant(base_pointer.cast());
            let index =
                m.base_raw_machine_assembler.int_ptr_constant((i as usize).wrapping_mul(size_of::<T>()) as isize);
            let params = AtomicLoadParameters::new(type_, order, MemoryAccessKind::Normal);
            let load: Ptr<Node> = if TAGGED_SIZE == 8 {
                m.base_raw_machine_assembler.atomic_load64(params, base, index)
            } else {
                m.base_raw_machine_assembler
                    .change_int32_to_int_ptr(m.base_raw_machine_assembler.atomic_load(params, base, index))
            };
            m.return_(load);
            <T as CheckEq>::check_eq(*buffer.cast::<T>().offset(i as isize), m.call_2());
        }
    }

    #[inline]
    pub unsafe fn atomic_store_tagged<T_2: Copy, T: Copy>(&self, type_: MachineType, order: AtomicMemoryOrder)
    where
        T: New + CmpNeImpl<Ptr<T>> + CheckEq + CmpEqImpl<Ptr<T>>,
        Self: InitBuffer<T, T_2>,
    {
        // This tests that tagged values are correctly transferred by atomic loads
        // and stores from in_buffer to out_buffer. For each particular element in
        // in_buffer, it is copied to a different index in out_buffer, and all other
        // indices are zapped, to test instructions of the correct width are
        // emitted.

        let num_elems: i32 = 16;
        rt::local!(in_buffer, [T; 16]);
        rt::construct_array(in_buffer.cast::<T>(), rt::len(in_buffer), |e_1| *e_1.m() = <T as New>::new());
        rt::local!(out_buffer, [T; 16]);
        rt::construct_array(out_buffer.cast::<T>(), rt::len(out_buffer), |e_2| *e_2.m() = <T as New>::new());
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut zap_value = <T as New>::new();
        mem_copy(zap_value.p().cast(), zap_data.p().cast(), size_of::<T>());
        <Self as InitBuffer<T, T_2>>::init_buffer(self, in_buffer.cast(), num_elems as usize, type_);
        let offset: i32 = 0;
        for x in 0..num_elems {
            let y = num_elems - x - 1;
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(self.i_isolate(), self.zone()));
            let ok: i32 = 0x29000 + x;
            let in_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(in_buffer.cast());
            let in_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((x as usize).wrapping_mul(size_of::<T>()) + offset as usize) as isize);
            let out_base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(out_buffer.cast());
            let out_index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .int_ptr_constant(((y as usize).wrapping_mul(size_of::<T>()) + offset as usize) as isize);
            let load_params = AtomicLoadParameters::new(type_, order, MemoryAccessKind::Normal);
            let store_params = AtomicStoreParameters::new(
                type_.representation(),
                WriteBarrierKind::NoWriteBarrier,
                order,
                MemoryAccessKind::Normal,
            );
            let load: Ptr<Node>;
            if TAGGED_SIZE == 4 {
                load = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_load(
                    load_params,
                    in_base,
                    in_index,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_store(
                    store_params,
                    out_base,
                    out_index,
                    load,
                );
            } else {
                // DCHECK(m.machine()->Is64());
                load = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_load64(
                    load_params,
                    in_base,
                    in_index,
                );
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_store64(
                    store_params,
                    out_base,
                    out_index,
                    load,
                    Ptr::null(),
                );
            }
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(ok));
            for z in 0..num_elems {
                *out_buffer.cast::<T>().offset(z as isize).m() = zap_value;
            }
            let _cmp = <T as CmpNeImpl<Ptr<T>>>::cmp_ne_impl(
                *in_buffer.cast::<T>().offset(x as isize),
                *out_buffer.cast::<T>().offset(y as isize),
            );
            rt::check!(_cmp, v8_fatal, c"in_buffer[x] != out_buffer[y]");
            check_eq!(ok, m.call(), c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            <T as CheckEq>::check_eq(
                *in_buffer.cast::<T>().offset(x as isize),
                *out_buffer.cast::<T>().offset(y as isize),
            );
            for z in 0..num_elems {
                if z != y {
                    let _cmp =
                        <T as CmpEqImpl<Ptr<T>>>::cmp_eq_impl(zap_value, *out_buffer.cast::<T>().offset(z as isize));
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
        type_info: ptr::null(),
        slots: AtomicLoadStoreCodegenTestVtable {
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

#[cfg(feature = "unittests")]
rt::forward!(AtomicLoadStoreCodegenTest as InitBuffer<TaggedHeapObject, HeapObject>: init_buffer(&self, buffer: Ptr<TaggedHeapObject>, length: usize, type_: MachineType) = Self::init_buffer::<TaggedHeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(AtomicLoadStoreCodegenTest as InitBuffer<TaggedObject, Object>: init_buffer(&self, buffer: Ptr<TaggedObject>, length: usize, type_: MachineType) = Self::init_buffer::<TaggedObject>);
#[cfg(feature = "unittests")]
rt::forward!(AtomicLoadStoreCodegenTest as InitBuffer<TaggedSmi, Smi>: init_buffer(&self, buffer: Ptr<TaggedSmi>, length: usize, type_: MachineType) = Self::init_buffer_smi);

pub trait InitBuffer<T, T_2>: Sized {
    unsafe fn init_buffer(&self, buffer: Ptr<T>, length: usize, type_: MachineType);
}

pub trait Construct: Sized {
    unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>);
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
rt::derives!(AtomicLoadStoreCodegenTestAcquireLoadIntegerTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadIntegerTest {
    pub unsafe fn test_body(&self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            rt::object!(m = RawMachineAssemblerTester::<i8>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Int8(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Int8().MemSize() == 8 {
                rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<i8>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            rt::object!(m = RawMachineAssemblerTester::<u8>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Uint8(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Uint8().MemSize() == 8 {
                rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<u8>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            rt::object!(m = RawMachineAssemblerTester::<i16>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Int16(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Int16().MemSize() == 8 {
                rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<i16>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            rt::object!(m = RawMachineAssemblerTester::<u16>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).int_ptr_constant(0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint16(),
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<u16>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Int32(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
            if MachineType::Int32().MemSize() == 8 {
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            rt::object!(m = RawMachineAssemblerTester::<u32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).int_ptr_constant(0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint32(),
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<u32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        let mut buffer = rt::room!([usize; 1]);
        rt::object!(m = RawMachineAssemblerTester::<usize>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let base = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
        let index = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).int_ptr_constant(0);
        let params =
            AtomicLoadParameters::new(MachineType::Uint64(), atomic_memory_order::ACQ_REL, MemoryAccessKind::Normal);
        if MachineType::Uint64().MemSize() == 8 {
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).atomic_load64(params, base, index));
        } else {
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).atomic_load(params, base, index));
        }
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            buffer[0] = i;
            let _cmp = i == m.call_2();
            rt::check!(_cmp, v8_fatal, c"i == m.Call()");
        }
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"AcquireLoadInteger".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 215)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 215), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 215), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestAcquireLoadIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestAcquireLoadIntegerTest>::new_atomic_load_store_codegen_test_acquire_load_integer_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadIntegerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_INTEGER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestAcquireLoadIntegerTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest {
    pub unsafe fn test_body(&self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            rt::object!(m = RawMachineAssemblerTester::<i8>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Int8(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Int8().MemSize() == 8 {
                rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<i8>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i8>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            rt::object!(m = RawMachineAssemblerTester::<u8>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Uint8(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Uint8().MemSize() == 8 {
                rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<u8>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<u8>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            rt::object!(m = RawMachineAssemblerTester::<i16>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Int16(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Int16().MemSize() == 8 {
                rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<i16>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i16>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            rt::object!(m = RawMachineAssemblerTester::<u16>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).int_ptr_constant(0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint16(),
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<u16>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<u16>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call_2();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int_ptr_constant(0);
            let params =
                AtomicLoadParameters::new(MachineType::Int32(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
            if MachineType::Int32().MemSize() == 8 {
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            rt::object!(m = RawMachineAssemblerTester::<u32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let base = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
            let index = rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).int_ptr_constant(0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint32(),
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).return_(
                    rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).atomic_load64(params, base, index),
                );
            } else {
                rt::base_after!(m, CallHelper<u32>, RawMachineAssembler)
                    .return_(rt::base_after!(m, CallHelper<u32>, RawMachineAssembler).atomic_load(params, base, index));
            }
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                buffer[0] = i;
                let _cmp = i == m.call();
                rt::check!(_cmp, v8_fatal, c"i == m.Call()");
            }
        }
        let mut buffer = rt::room!([usize; 1]);
        rt::object!(m = RawMachineAssemblerTester::<usize>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let base = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).pointer_constant(buffer[0].p().cast());
        let index = rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).int_ptr_constant(0);
        let params =
            AtomicLoadParameters::new(MachineType::Uint64(), atomic_memory_order::SEQ_CST, MemoryAccessKind::Normal);
        if MachineType::Uint64().MemSize() == 8 {
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).atomic_load64(params, base, index));
        } else {
            rt::base_after!(m, CallHelper<usize>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<usize>, RawMachineAssembler).atomic_load(params, base, index));
        }
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            buffer[0] = i;
            let _cmp = i == m.call_2();
            rt::check!(_cmp, v8_fatal, c"i == m.Call()");
        }
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_INTEGER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_load_integer_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_INTEGER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"SeqCstLoadInteger".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 234), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest>::new_atomic_load_store_codegen_test_seq_cst_load_integer_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadIntegerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_INTEGER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstLoadIntegerTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestAcquireLoadTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTestAcquireLoadTaggedTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadTaggedTest {
    pub unsafe fn test_body(&self) {
        self.atomic_load_tagged::<Smi, TaggedSmi>(MachineType::TaggedSigned(), atomic_memory_order::ACQ_REL);
        self.atomic_load_tagged::<HeapObject, TaggedHeapObject>(
            MachineType::TaggedPointer(),
            atomic_memory_order::ACQ_REL,
        );
        self.atomic_load_tagged::<Object, TaggedObject>(MachineType::AnyTagged(), atomic_memory_order::ACQ_REL);
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_acquire_load_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"AcquireLoadTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 253)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 253), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestAcquireLoadTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestAcquireLoadTaggedTest>::new_atomic_load_store_codegen_test_acquire_load_tagged_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestAcquireLoadTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_ACQUIRE_LOAD_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestAcquireLoadTaggedTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest {
    pub unsafe fn test_body(&self) {
        self.atomic_load_tagged::<Smi, TaggedSmi>(MachineType::TaggedSigned(), atomic_memory_order::SEQ_CST);
        self.atomic_load_tagged::<HeapObject, TaggedHeapObject>(
            MachineType::TaggedPointer(),
            atomic_memory_order::SEQ_CST,
        );
        self.atomic_load_tagged::<Object, TaggedObject>(MachineType::AnyTagged(), atomic_memory_order::SEQ_CST);
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_load_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"SeqCstLoadTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 262)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 262), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 262), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestSeqCstLoadTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest>::new_atomic_load_store_codegen_test_seq_cst_load_tagged_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstLoadTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_LOAD_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstLoadTaggedTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestReleaseStoreIntegerTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTestReleaseStoreIntegerTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreIntegerTest {
    pub unsafe fn test_body(&self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int8()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Int8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int8().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            buffer[0] = 255;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Uint8()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int16()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Int16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int16().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            buffer[0] = 65535;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Uint16()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int32()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Int32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int32().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            buffer[0] = u32::MAX;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Uint32()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::ACQ_REL,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        let mut buffer = rt::room!([usize; 1]);
        buffer[0] = usize::MAX;
        rt::object!(
            m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint64()
            )
        );
        let value = m.parameter(0);
        let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
        let index = m.base_raw_machine_assembler.int_ptr_constant(0);
        let params = AtomicStoreParameters::new(
            MachineType::Uint64().representation(),
            WriteBarrierKind::NoWriteBarrier,
            atomic_memory_order::ACQ_REL,
            MemoryAccessKind::Normal,
        );
        if MachineType::Uint64().MemSize() == 8 {
            m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
        } else {
            m.base_raw_machine_assembler.atomic_store(params, base, index, value);
        }
        let ok: i32 = 0x29000;
        m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let _cmp = ok == m.call(i);
            rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
            let _cmp = i == buffer[0];
            rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
        }
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_INTEGER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_release_store_integer_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_INTEGER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReleaseStoreInteger".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 298)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 298), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 298), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestReleaseStoreIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestReleaseStoreIntegerTest>::new_atomic_load_store_codegen_test_release_store_integer_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreIntegerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_INTEGER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestReleaseStoreIntegerTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest {
    pub unsafe fn test_body(&self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int8()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Int8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int8().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::int8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            buffer[0] = 255;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Uint8()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint8().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::uint8_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int16()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Int16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int16().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::int16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            buffer[0] = 65535;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Uint16()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint16().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::uint16_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            buffer[0] = -1;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int32()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Int32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Int32().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            buffer[0] = u32::MAX;
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Uint32()
                )
            );
            let value = m.parameter(0);
            let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
            let index = m.base_raw_machine_assembler.int_ptr_constant(0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint32().representation(),
                WriteBarrierKind::NoWriteBarrier,
                atomic_memory_order::SEQ_CST,
                MemoryAccessKind::Normal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
            } else {
                m.base_raw_machine_assembler.atomic_store(params, base, index, value);
            }
            let ok: i32 = 0x29000;
            m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
            let range = ValueHelper::uint32_vector();
            for i in rt::values(range.begin(), range.end()) {
                let _cmp = ok == m.call(i);
                rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
                let _cmp = i == buffer[0];
                rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
            }
        }
        let mut buffer = rt::room!([usize; 1]);
        buffer[0] = usize::MAX;
        rt::object!(
            m = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint64()
            )
        );
        let value = m.parameter(0);
        let base = m.base_raw_machine_assembler.pointer_constant(buffer[0].p().cast());
        let index = m.base_raw_machine_assembler.int_ptr_constant(0);
        let params = AtomicStoreParameters::new(
            MachineType::Uint64().representation(),
            WriteBarrierKind::NoWriteBarrier,
            atomic_memory_order::SEQ_CST,
            MemoryAccessKind::Normal,
        );
        if MachineType::Uint64().MemSize() == 8 {
            m.base_raw_machine_assembler.atomic_store64(params, base, index, value, Ptr::null());
        } else {
            m.base_raw_machine_assembler.atomic_store(params, base, index, value);
        }
        let ok: i32 = 0x29000;
        m.return_i32(m.base_raw_machine_assembler.int32_constant(ok));
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let _cmp = ok == m.call(i);
            rt::check!(_cmp, v8_fatal, c"OK == m.Call(i)");
            let _cmp = i == buffer[0];
            rt::check!(_cmp, v8_fatal, c"i == buffer[0]");
        }
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_INTEGER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_store_integer_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_INTEGER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"SeqCstStoreInteger".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 317)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 317), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreIntegerTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest>::new_atomic_load_store_codegen_test_seq_cst_store_integer_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreIntegerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_INTEGER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstStoreIntegerTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestReleaseStoreTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTestReleaseStoreTaggedTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreTaggedTest {
    pub unsafe fn test_body(&self) {
        self.atomic_store_tagged::<Smi, TaggedSmi>(MachineType::TaggedSigned(), atomic_memory_order::ACQ_REL);
        self.atomic_store_tagged::<HeapObject, TaggedHeapObject>(
            MachineType::TaggedPointer(),
            atomic_memory_order::ACQ_REL,
        );
        self.atomic_store_tagged::<Object, TaggedObject>(MachineType::AnyTagged(), atomic_memory_order::ACQ_REL);
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_release_store_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReleaseStoreTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 336)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 336), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 336), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestReleaseStoreTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestReleaseStoreTaggedTest>::new_atomic_load_store_codegen_test_release_store_tagged_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestReleaseStoreTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_RELEASE_STORE_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestReleaseStoreTaggedTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest {
    pub base: AtomicLoadStoreCodegenTest,
}

#[cfg(feature = "unittests")]
rt::derives!(AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest, base: AtomicLoadStoreCodegenTest);

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest {
    pub unsafe fn test_body(&self) {
        self.atomic_store_tagged::<Smi, TaggedSmi>(MachineType::TaggedSigned(), atomic_memory_order::SEQ_CST);
        self.atomic_store_tagged::<HeapObject, TaggedHeapObject>(
            MachineType::TaggedPointer(),
            atomic_memory_order::SEQ_CST,
        );
        self.atomic_store_tagged::<Object, TaggedObject>(MachineType::AnyTagged(), atomic_memory_order::SEQ_CST);
    }
}

#[cfg(feature = "unittests")]
pub static ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_atomic_load_store_codegen_test_seq_cst_store_tagged_test_test_info() {
    *ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicLoadStoreCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"SeqCstStoreTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 345)).0), get_type_id_atomic_load_store_codegen_test(), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 345), SuiteApiResolver::<AtomicLoadStoreCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".p(), 345), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicLoadStoreCodegenTestSeqCstStoreTaggedTest>(TestFactoryImpl::<AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest>::new_atomic_load_store_codegen_test_seq_cst_store_tagged_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl AtomicLoadStoreCodegenTestSeqCstStoreTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AtomicLoadStoreCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ATOMIC_LOAD_STORE_CODEGEN_TEST_SEQ_CST_STORE_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AtomicLoadStoreCodegenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicLoadStoreCodegenTestSeqCstStoreTaggedTestVtable {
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
