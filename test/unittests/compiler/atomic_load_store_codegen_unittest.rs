// Copyright 2021 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/atomic-load-store-codegen-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1135_41135, __Cr_unique_ptr_df78_edf78, make_unique_T_712, unique_ptr_0749, unique_ptr_10b9,
    unique_ptr_1b93, unique_ptr_2a25, unique_ptr_cc3d, unique_ptr_f516,
};
use crate::lib::string::string;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_d0d1d, base_CmpEQImpl_T_T_424_eb435,
};
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{kTaggedSize, kZapValue};
use crate::src::compiler::globals::memory_access_kind;
use crate::src::compiler::machine_operator::{AtomicLoadParameters, AtomicStoreParameters};
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::base::logging::CmpEQImpl_5af9;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi};
use crate::src::utils::memcopy::MemCopy;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref;
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, CheckEq_Tagged_HeapObject, CheckEq_Tagged_Object, CheckEq_Tagged_Smi,
    RawMachineAssemblerTester_i16, RawMachineAssemblerTester_i32, RawMachineAssemblerTester_i8,
    RawMachineAssemblerTester_u16, RawMachineAssemblerTester_u32, RawMachineAssemblerTester_u8,
    RawMachineAssemblerTester_usize,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_b471, CmpEQImpl_i16_i16, CmpNEImpl_2ff3, CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref, CmpNEImpl_b115,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_AtomicLoadStoreCodegenTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest),
    pub Setup: unsafe fn(*mut AtomicLoadStoreCodegenTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_VTABLE: rt::Const<(rt::VTable<AtomicLoadStoreCodegenTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicLoadStoreCodegenTest_vtable {
            destroy: AtomicLoadStoreCodegenTest::dtor,
            delete: |p0| unsafe {
                AtomicLoadStoreCodegenTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AtomicLoadStoreCodegenTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const AtomicLoadStoreCodegenTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn InitBuffer<T: Copy>(this: *mut Self, buffer: *mut T, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<T>().wrapping_mul(length);
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happening during load.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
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
    pub unsafe fn InitBuffer_Smi(this: *mut Self, buffer: *mut Tagged_Smi, length: usize, type_: MachineType) {
        let kBufferSize: usize = size_of::<Tagged_Smi>().wrapping_mul(length);
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happening during load.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let smi_view = buffer.add(0);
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
    pub unsafe fn AtomicLoadTagged_HeapObject(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder) {
        let kNumElems: i32 = 16;
        rt::local!(buffer, [Tagged_HeapObject; 16]);
        rt::construct_array(buffer as *mut Tagged_HeapObject, rt::len(buffer), |e_1| *e_1 = Tagged_HeapObject::new());
        Self::InitBuffer::<Tagged_HeapObject>(this, buffer as *mut Tagged_HeapObject, kNumElems as usize, type_);
        for i in 0..kNumElems {
            rt::local!(m, BufferedRawMachineAssemblerTester<Tagged_HeapObject>);
            BufferedRawMachineAssemblerTester::<Tagged_HeapObject>::compiler_ctor_Isolate_ptr_Zone_ptr_106_68d63(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let mut base_pointer = &raw mut (*buffer)[0];
            base_pointer = base_pointer;
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                base_pointer as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                (i as usize).wrapping_mul(size_of::<Tagged_HeapObject>()) as isize,
            );
            let params = AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal);
            let load: *mut Node = if kTaggedSize == 8 {
                RawMachineAssembler::AtomicLoad64(&raw mut (*m).base.base_RawMachineAssembler, params, base, index)
            } else {
                RawMachineAssembler::ChangeInt32ToIntPtr(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base.base_RawMachineAssembler, params, base, index),
                )
            };
            BufferedRawMachineAssemblerTester::<Tagged_HeapObject>::compiler_Return_Node_ptr_d5d49(m, load);
            CheckEq_Tagged_HeapObject(
                *(buffer as *mut Tagged_HeapObject).offset(i as isize),
                BufferedRawMachineAssemblerTester::<Tagged_HeapObject>::compiler_Call_155_05a93(m),
            );
        }
    }

    #[inline]
    pub unsafe fn AtomicLoadTagged_Object(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder) {
        let kNumElems: i32 = 16;
        rt::local!(buffer, [Tagged_Object; 16]);
        rt::construct_array(buffer as *mut Tagged_Object, rt::len(buffer), |e_1| *e_1 = Tagged_Object::new());
        Self::InitBuffer::<Tagged_Object>(this, buffer as *mut Tagged_Object, kNumElems as usize, type_);
        for i in 0..kNumElems {
            rt::local!(m, BufferedRawMachineAssemblerTester<Tagged_Object>);
            BufferedRawMachineAssemblerTester::<Tagged_Object>::compiler_ctor_Isolate_ptr_Zone_ptr_106_a4044(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let mut base_pointer = &raw mut (*buffer)[0];
            base_pointer = base_pointer;
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                base_pointer as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                (i as usize).wrapping_mul(size_of::<Tagged_Object>()) as isize,
            );
            let params = AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal);
            let load: *mut Node = if kTaggedSize == 8 {
                RawMachineAssembler::AtomicLoad64(&raw mut (*m).base.base_RawMachineAssembler, params, base, index)
            } else {
                RawMachineAssembler::ChangeInt32ToIntPtr(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base.base_RawMachineAssembler, params, base, index),
                )
            };
            BufferedRawMachineAssemblerTester::<Tagged_Object>::compiler_Return_Node_ptr_d5d49(m, load);
            CheckEq_Tagged_Object(
                *(buffer as *mut Tagged_Object).offset(i as isize),
                BufferedRawMachineAssemblerTester::<Tagged_Object>::compiler_Call_155_55c56(m),
            );
        }
    }

    #[inline]
    pub unsafe fn AtomicLoadTagged_Smi(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder) {
        let kNumElems: i32 = 16;
        rt::local!(buffer, [Tagged_Smi; 16]);
        rt::construct_array(buffer as *mut Tagged_Smi, rt::len(buffer), |e_1| *e_1 = Tagged_Smi::new());
        Self::InitBuffer_Smi(this, buffer as *mut Tagged_Smi, kNumElems as usize, type_);
        for i in 0..kNumElems {
            rt::local!(m, BufferedRawMachineAssemblerTester<Tagged_Smi>);
            BufferedRawMachineAssemblerTester::<Tagged_Smi>::compiler_ctor_Isolate_ptr_Zone_ptr_106_a2b54(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let mut base_pointer = &raw mut (*buffer)[0];
            base_pointer = base_pointer;
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                base_pointer as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                (i as usize).wrapping_mul(size_of::<Tagged_Smi>()) as isize,
            );
            let params = AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal);
            let load: *mut Node = if kTaggedSize == 8 {
                RawMachineAssembler::AtomicLoad64(&raw mut (*m).base.base_RawMachineAssembler, params, base, index)
            } else {
                RawMachineAssembler::ChangeInt32ToIntPtr(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base.base_RawMachineAssembler, params, base, index),
                )
            };
            BufferedRawMachineAssemblerTester::<Tagged_Smi>::compiler_Return_Node_ptr_d5d49(m, load);
            CheckEq_Tagged_Smi(
                *(buffer as *mut Tagged_Smi).offset(i as isize),
                BufferedRawMachineAssemblerTester::<Tagged_Smi>::compiler_Call_155_efe32(m),
            );
        }
    }

    #[inline]
    pub unsafe fn AtomicStoreTagged_HeapObject(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder) {
        // This tests that tagged values are correctly transferred by atomic loads
        // and stores from in_buffer to out_buffer. For each particular element in
        // in_buffer, it is copied to a different index in out_buffer, and all other
        // indices are zapped, to test instructions of the correct width are
        // emitted.

        let kNumElems: i32 = 16;
        rt::local!(in_buffer, [Tagged_HeapObject; 16]);
        rt::construct_array(in_buffer as *mut Tagged_HeapObject, rt::len(in_buffer), |e_1| {
            *e_1 = Tagged_HeapObject::new()
        });
        rt::local!(out_buffer, [Tagged_HeapObject; 16]);
        rt::construct_array(out_buffer as *mut Tagged_HeapObject, rt::len(out_buffer), |e_2| {
            *e_2 = Tagged_HeapObject::new()
        });
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = Tagged_HeapObject::new();
        MemCopy(
            &raw mut zap_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<Tagged_HeapObject>(),
        );
        Self::InitBuffer::<Tagged_HeapObject>(this, in_buffer as *mut Tagged_HeapObject, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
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
                (x as usize).wrapping_mul(size_of::<Tagged_HeapObject>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<Tagged_HeapObject>()).wrapping_add(offset as usize) as isize,
            );
            let load_params = AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal);
            let store_params =
                AtomicStoreParameters::new(type_.representation(), kNoWriteBarrier, order, memory_access_kind::kNormal);
            let load: *mut Node;
            if kTaggedSize == 4 {
                load = RawMachineAssembler::AtomicLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base_RawMachineAssembler,
                    store_params,
                    out_base,
                    out_index,
                    load,
                );
            } else {
                load = RawMachineAssembler::AtomicLoad64(
                    &raw mut (*m).base_RawMachineAssembler,
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base_RawMachineAssembler,
                    store_params,
                    out_base,
                    out_index,
                    load,
                    std::ptr::null_mut::<Node>(),
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut Tagged_HeapObject).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_b115(
                *(in_buffer as *mut Tagged_HeapObject).offset(x as isize),
                *(out_buffer as *mut Tagged_HeapObject).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp =
                base_CmpEQImpl_T_T_424_52daf(OK, CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_Tagged_HeapObject(
                *(in_buffer as *mut Tagged_HeapObject).offset(x as isize),
                *(out_buffer as *mut Tagged_HeapObject).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_b471(zap_value, *(out_buffer as *mut Tagged_HeapObject).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn AtomicStoreTagged_Object(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder) {
        // This tests that tagged values are correctly transferred by atomic loads
        // and stores from in_buffer to out_buffer. For each particular element in
        // in_buffer, it is copied to a different index in out_buffer, and all other
        // indices are zapped, to test instructions of the correct width are
        // emitted.

        let kNumElems: i32 = 16;
        rt::local!(in_buffer, [Tagged_Object; 16]);
        rt::construct_array(in_buffer as *mut Tagged_Object, rt::len(in_buffer), |e_1| *e_1 = Tagged_Object::new());
        rt::local!(out_buffer, [Tagged_Object; 16]);
        rt::construct_array(out_buffer as *mut Tagged_Object, rt::len(out_buffer), |e_2| *e_2 = Tagged_Object::new());
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = Tagged_Object::new();
        MemCopy(
            &raw mut zap_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<Tagged_Object>(),
        );
        Self::InitBuffer::<Tagged_Object>(this, in_buffer as *mut Tagged_Object, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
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
                (x as usize).wrapping_mul(size_of::<Tagged_Object>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<Tagged_Object>()).wrapping_add(offset as usize) as isize,
            );
            let load_params = AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal);
            let store_params =
                AtomicStoreParameters::new(type_.representation(), kNoWriteBarrier, order, memory_access_kind::kNormal);
            let load: *mut Node;
            if kTaggedSize == 4 {
                load = RawMachineAssembler::AtomicLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base_RawMachineAssembler,
                    store_params,
                    out_base,
                    out_index,
                    load,
                );
            } else {
                load = RawMachineAssembler::AtomicLoad64(
                    &raw mut (*m).base_RawMachineAssembler,
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base_RawMachineAssembler,
                    store_params,
                    out_base,
                    out_index,
                    load,
                    std::ptr::null_mut::<Node>(),
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut Tagged_Object).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_2ff3(
                *(in_buffer as *mut Tagged_Object).offset(x as isize),
                *(out_buffer as *mut Tagged_Object).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp =
                base_CmpEQImpl_T_T_424_52daf(OK, CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_Tagged_Object(
                *(in_buffer as *mut Tagged_Object).offset(x as isize),
                *(out_buffer as *mut Tagged_Object).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_5af9(zap_value, *(out_buffer as *mut Tagged_Object).offset(z as isize));
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn AtomicStoreTagged_Smi(this: *mut Self, type_: MachineType, order: AtomicMemoryOrder) {
        // This tests that tagged values are correctly transferred by atomic loads
        // and stores from in_buffer to out_buffer. For each particular element in
        // in_buffer, it is copied to a different index in out_buffer, and all other
        // indices are zapped, to test instructions of the correct width are
        // emitted.

        let kNumElems: i32 = 16;
        rt::local!(in_buffer, [Tagged_Smi; 16]);
        rt::construct_array(in_buffer as *mut Tagged_Smi, rt::len(in_buffer), |e_1| *e_1 = Tagged_Smi::new());
        rt::local!(out_buffer, [Tagged_Smi; 16]);
        rt::construct_array(out_buffer as *mut Tagged_Smi, rt::len(out_buffer), |e_2| *e_2 = Tagged_Smi::new());
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut zap_value = Tagged_Smi::new();
        MemCopy(&raw mut zap_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<Tagged_Smi>());
        Self::InitBuffer_Smi(this, in_buffer as *mut Tagged_Smi, kNumElems as usize, type_);
        let offset: i32 = 0;
        for x in 0..kNumElems {
            let y = kNumElems.wrapping_sub(x).wrapping_sub(1);
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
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
                (x as usize).wrapping_mul(size_of::<Tagged_Smi>()).wrapping_add(offset as usize) as isize,
            );
            let out_base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                out_buffer as *mut rt::c_void,
            );
            let out_index = RawMachineAssembler::IntPtrConstant(
                &raw mut (*m).base_RawMachineAssembler,
                (y as usize).wrapping_mul(size_of::<Tagged_Smi>()).wrapping_add(offset as usize) as isize,
            );
            let load_params = AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal);
            let store_params =
                AtomicStoreParameters::new(type_.representation(), kNoWriteBarrier, order, memory_access_kind::kNormal);
            let load: *mut Node;
            if kTaggedSize == 4 {
                load = RawMachineAssembler::AtomicLoad(
                    &raw mut (*m).base_RawMachineAssembler,
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base_RawMachineAssembler,
                    store_params,
                    out_base,
                    out_index,
                    load,
                );
            } else {
                load = RawMachineAssembler::AtomicLoad64(
                    &raw mut (*m).base_RawMachineAssembler,
                    load_params,
                    in_base,
                    in_index,
                );
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base_RawMachineAssembler,
                    store_params,
                    out_base,
                    out_index,
                    load,
                    std::ptr::null_mut::<Node>(),
                );
            }
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, OK),
            );
            for z in 0..kNumElems {
                *(out_buffer as *mut Tagged_Smi).offset(z as isize) = zap_value;
            }
            let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
                *(in_buffer as *mut Tagged_Smi).offset(x as isize),
                *(out_buffer as *mut Tagged_Smi).offset(y as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"in_buffer[x] != out_buffer[y]");
            let _cmp =
                base_CmpEQImpl_T_T_424_52daf(OK, CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>));
            rt::check!(_cmp, V8_Fatal, c"OK == m.Call()");
            // Mostly same as CHECK_EQ() but customized for compressed tagged values.
            CheckEq_Tagged_Smi(
                *(in_buffer as *mut Tagged_Smi).offset(x as isize),
                *(out_buffer as *mut Tagged_Smi).offset(y as isize),
            );
            for z in 0..kNumElems {
                if z != y {
                    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
                        zap_value,
                        *(out_buffer as *mut Tagged_Smi).offset(z as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"zap_value == out_buffer[z]");
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            rt::local!(m, RawMachineAssemblerTester_i8);
            RawMachineAssemblerTester_i8::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Int8(),
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_1 = ValueHelper::int8_vector();
            for i in rt::values(range_1.begin(), range_1.end()) {
                buffer[0] = i;
                let _cmp =
                    base_CmpEQImpl_T_T_424_d0d1d(i, CallHelper::<i8>::compiler_Call_27_e8a55(m as *mut CallHelper<i8>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            rt::local!(m, RawMachineAssemblerTester_u8);
            RawMachineAssemblerTester_u8::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_2 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint8(),
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_2 = ValueHelper::uint8_vector();
            for i in rt::values(range_2.begin(), range_2.end()) {
                buffer[0] = i;
                let _cmp =
                    base_CmpEQImpl_T_T_424_16181(i, CallHelper::<u8>::compiler_Call_27_962df(m as *mut CallHelper<u8>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            rt::local!(m, RawMachineAssemblerTester_i16);
            RawMachineAssemblerTester_i16::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_3 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Int16(),
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_3 = ValueHelper::int16_vector();
            for i in rt::values(range_3.begin(), range_3.end()) {
                buffer[0] = i;
                let _cmp = CmpEQImpl_i16_i16(i, CallHelper::<i16>::compiler_Call_27_cae2e(m as *mut CallHelper<i16>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            rt::local!(m, RawMachineAssemblerTester_u16);
            RawMachineAssemblerTester_u16::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_4 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint16(),
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_4 = ValueHelper::uint16_vector();
            for i in rt::values(range_4.begin(), range_4.end()) {
                buffer[0] = i;
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    i,
                    CallHelper::<u16>::compiler_Call_27_85469(m as *mut CallHelper<u16>),
                );
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_5 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Int32(),
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_5 = ValueHelper::int32_vector();
            for i in rt::values(range_5.begin(), range_5.end()) {
                buffer[0] = i;
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    i,
                    CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>),
                );
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            rt::local!(m, RawMachineAssemblerTester_u32);
            RawMachineAssemblerTester_u32::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_6 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint32(),
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_6 = ValueHelper::uint32_vector();
            for i in rt::values(range_6.begin(), range_6.end()) {
                buffer[0] = i;
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    i,
                    CallHelper::<u32>::compiler_Call_27_f2620(m as *mut CallHelper<u32>),
                );
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            rt::local!(m, RawMachineAssemblerTester_usize);
            RawMachineAssemblerTester_usize::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_7 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint64(),
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_7 = ValueHelper::uint64_vector();
            for i in rt::values(range_7.begin(), range_7.end()) {
                buffer[0] = i;
                let _cmp =
                    CmpEQImpl_usize_usize(i, CallHelper::<usize>::compiler_Call_27_963fe(m as *mut CallHelper<usize>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
    }
}

pub static AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0749);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AcquireLoadInteger".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_0749::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test>::internal_new_8cd0d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_AcquireLoadInteger_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            rt::local!(m, RawMachineAssemblerTester_i8);
            RawMachineAssemblerTester_i8::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Int8(),
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_1 = ValueHelper::int8_vector();
            for i in rt::values(range_1.begin(), range_1.end()) {
                buffer[0] = i;
                let _cmp =
                    base_CmpEQImpl_T_T_424_d0d1d(i, CallHelper::<i8>::compiler_Call_27_e8a55(m as *mut CallHelper<i8>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            rt::local!(m, RawMachineAssemblerTester_u8);
            RawMachineAssemblerTester_u8::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_2 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint8(),
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_2 = ValueHelper::uint8_vector();
            for i in rt::values(range_2.begin(), range_2.end()) {
                buffer[0] = i;
                let _cmp =
                    base_CmpEQImpl_T_T_424_16181(i, CallHelper::<u8>::compiler_Call_27_962df(m as *mut CallHelper<u8>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            rt::local!(m, RawMachineAssemblerTester_i16);
            RawMachineAssemblerTester_i16::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_3 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Int16(),
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_3 = ValueHelper::int16_vector();
            for i in rt::values(range_3.begin(), range_3.end()) {
                buffer[0] = i;
                let _cmp = CmpEQImpl_i16_i16(i, CallHelper::<i16>::compiler_Call_27_cae2e(m as *mut CallHelper<i16>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            rt::local!(m, RawMachineAssemblerTester_u16);
            RawMachineAssemblerTester_u16::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_4 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint16(),
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_4 = ValueHelper::uint16_vector();
            for i in rt::values(range_4.begin(), range_4.end()) {
                buffer[0] = i;
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    i,
                    CallHelper::<u16>::compiler_Call_27_85469(m as *mut CallHelper<u16>),
                );
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_5 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Int32(),
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_5 = ValueHelper::int32_vector();
            for i in rt::values(range_5.begin(), range_5.end()) {
                buffer[0] = i;
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    i,
                    CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>),
                );
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            rt::local!(m, RawMachineAssemblerTester_u32);
            RawMachineAssemblerTester_u32::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_6 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint32(),
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_6 = ValueHelper::uint32_vector();
            for i in rt::values(range_6.begin(), range_6.end()) {
                buffer[0] = i;
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    i,
                    CallHelper::<u32>::compiler_Call_27_f2620(m as *mut CallHelper<u32>),
                );
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            rt::local!(m, RawMachineAssemblerTester_usize);
            RawMachineAssemblerTester_usize::ctor(
                m,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
            let _m_7 = rt::guard(m);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base_RawMachineAssembler, 0);
            let params = AtomicLoadParameters::new(
                MachineType::Uint64(),
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad64(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            } else {
                RawMachineAssembler::Return(
                    &raw mut (*m).base_RawMachineAssembler,
                    RawMachineAssembler::AtomicLoad(&raw mut (*m).base_RawMachineAssembler, params, base, index),
                );
            }
            let range_7 = ValueHelper::uint64_vector();
            for i in rt::values(range_7.begin(), range_7.end()) {
                buffer[0] = i;
                let _cmp =
                    CmpEQImpl_usize_usize(i, CallHelper::<usize>::compiler_Call_27_963fe(m as *mut CallHelper<usize>));
                rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
            }
        }
    }
}

pub static AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_df78_edf78);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SeqCstLoadInteger".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_df78_edf78::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test>::internal_new_61afb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_SeqCstLoadInteger_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AtomicLoadStoreCodegenTest::AtomicLoadTagged_Smi(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::kAcqRel,
        );
        AtomicLoadStoreCodegenTest::AtomicLoadTagged_HeapObject(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::kAcqRel,
        );
        AtomicLoadStoreCodegenTest::AtomicLoadTagged_Object(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::kAcqRel,
        );
    }
}

pub static AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_10b9);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AcquireLoadTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                253,
            ),
            unique_ptr_10b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test>::internal_new_fe2f9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_AcquireLoadTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AtomicLoadStoreCodegenTest::AtomicLoadTagged_Smi(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::kSeqCst,
        );
        AtomicLoadStoreCodegenTest::AtomicLoadTagged_HeapObject(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::kSeqCst,
        );
        AtomicLoadStoreCodegenTest::AtomicLoadTagged_Object(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::kSeqCst,
        );
    }
}

pub static AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b93);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SeqCstLoadTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_1b93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test>::internal_new_86e5c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_SeqCstLoadTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            buffer[0] = -1;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Int8());
            let _m = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int8().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_1 = ValueHelper::int8_vector();
            for i in rt::values(range_1.begin(), range_1.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_i8(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            buffer[0] = 255;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint8());
            let _m_2 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint8().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_2 = ValueHelper::uint8_vector();
            for i in rt::values(range_2.begin(), range_2.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_u8(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_16181(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            buffer[0] = -1;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Int16());
            let _m_3 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int16().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_3 = ValueHelper::int16_vector();
            for i in rt::values(range_3.begin(), range_3.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_i16(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = CmpEQImpl_i16_i16(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            buffer[0] = 65535;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint16());
            let _m_4 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint16().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_4 = ValueHelper::uint16_vector();
            for i in rt::values(range_4.begin(), range_4.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_u16(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            buffer[0] = -1;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Int32());
            let _m_5 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int32().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_5 = ValueHelper::int32_vector();
            for i in rt::values(range_5.begin(), range_5.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    OK,
                    BufferedRawMachineAssemblerTester::<i32>::compiler_Call_i32_i32_155_bf5a2(m, i),
                );
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            buffer[0] = u32::MAX;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint32());
            let _m_6 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint32().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_6 = ValueHelper::uint32_vector();
            for i in rt::values(range_6.begin(), range_6.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    OK,
                    BufferedRawMachineAssemblerTester::<i32>::compiler_Call_u32_u32_155_72a04(m, i),
                );
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            buffer[0] = usize::MAX;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint64());
            let _m_7 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint64().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kAcqRel,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_7 = ValueHelper::uint64_vector();
            for i in rt::values(range_7.begin(), range_7.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    OK,
                    BufferedRawMachineAssemblerTester::<i32>::compiler_Call_usize_usize_155_f4270(m, i),
                );
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = CmpEQImpl_usize_usize(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
    }
}

pub static AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1135_41135);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReleaseStoreInteger".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    298,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                298,
            ),
            __Cr_unique_ptr_1135_41135::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test>::internal_new_a4e8e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_ReleaseStoreInteger_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut buffer = rt::room!([i8; 1]);
            buffer[0] = -1;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Int8());
            let _m = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int8().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Int8().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_1 = ValueHelper::int8_vector();
            for i in rt::values(range_1.begin(), range_1.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_i8(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u8; 1]);
            buffer[0] = 255;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint8());
            let _m_2 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint8().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint8().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_2 = ValueHelper::uint8_vector();
            for i in rt::values(range_2.begin(), range_2.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_u8(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_16181(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i16; 1]);
            buffer[0] = -1;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Int16());
            let _m_3 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int16().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Int16().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_3 = ValueHelper::int16_vector();
            for i in rt::values(range_3.begin(), range_3.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_i16(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = CmpEQImpl_i16_i16(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u16; 1]);
            buffer[0] = 65535;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint16());
            let _m_4 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint16().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint16().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_4 = ValueHelper::uint16_vector();
            for i in rt::values(range_4.begin(), range_4.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(OK, BufferedRawMachineAssemblerTester::<i32>::Call_u16(m, i));
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([i32; 1]);
            buffer[0] = -1;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Int32());
            let _m_5 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Int32().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Int32().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_5 = ValueHelper::int32_vector();
            for i in rt::values(range_5.begin(), range_5.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    OK,
                    BufferedRawMachineAssemblerTester::<i32>::compiler_Call_i32_i32_155_bf5a2(m, i),
                );
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([u32; 1]);
            buffer[0] = u32::MAX;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint32());
            let _m_6 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint32().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint32().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_6 = ValueHelper::uint32_vector();
            for i in rt::values(range_6.begin(), range_6.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    OK,
                    BufferedRawMachineAssemblerTester::<i32>::compiler_Call_u32_u32_155_72a04(m, i),
                );
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
        {
            let mut buffer = rt::room!([usize; 1]);
            buffer[0] = usize::MAX;
            rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
            BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(m, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone), MachineType::Uint64());
            let _m_7 = rt::guard(m);
            let value = BufferedRawMachineAssemblerTester::<i32>::Parameter(m, 0);
            let base = RawMachineAssembler::PointerConstant(
                &raw mut (*m).base.base_RawMachineAssembler,
                &raw mut buffer[0] as *mut rt::c_void,
            );
            let index = RawMachineAssembler::IntPtrConstant(&raw mut (*m).base.base_RawMachineAssembler, 0);
            let params = AtomicStoreParameters::new(
                MachineType::Uint64().representation(),
                kNoWriteBarrier,
                atomic_memory_order::kSeqCst,
                memory_access_kind::kNormal,
            );
            if MachineType::Uint64().MemSize() == 8 {
                RawMachineAssembler::AtomicStore64(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                    std::ptr::null_mut::<Node>(),
                );
            } else {
                RawMachineAssembler::AtomicStore(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    params,
                    base,
                    index,
                    value,
                );
            }
            let OK: i32 = 0x29000;
            BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
                m,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, OK),
            );
            let range_7 = ValueHelper::uint64_vector();
            for i in rt::values(range_7.begin(), range_7.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    OK,
                    BufferedRawMachineAssemblerTester::<i32>::compiler_Call_usize_usize_155_f4270(m, i),
                );
                rt::check!(_cmp, V8_Fatal, c"OK == m.Call(i)");
                let _cmp = CmpEQImpl_usize_usize(i, buffer[0]);
                rt::check!(_cmp, V8_Fatal, c"i == buffer[0]");
            }
        }
    }
}

pub static AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc3d);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SeqCstStoreInteger".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_cc3d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test>::internal_new_ce966(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_SeqCstStoreInteger_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AtomicLoadStoreCodegenTest::AtomicStoreTagged_Smi(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::kAcqRel,
        );
        AtomicLoadStoreCodegenTest::AtomicStoreTagged_HeapObject(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::kAcqRel,
        );
        AtomicLoadStoreCodegenTest::AtomicStoreTagged_Object(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::kAcqRel,
        );
    }
}

pub static AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f516);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReleaseStoreTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                336,
            ),
            unique_ptr_f516::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test>::internal_new_6e9fa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_ReleaseStoreTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test {
    pub base: AtomicLoadStoreCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test),
    pub delete: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test),
    pub SetUp: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test),
    pub TearDown: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test),
    pub TestBody: unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test),
    pub Setup:
        unsafe fn(*mut AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_vtable {
        destroy: AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test::dtor,
        delete: |p0| unsafe {
            AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AtomicLoadStoreCodegenTest::ctor(this as *mut AtomicLoadStoreCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        AtomicLoadStoreCodegenTest::AtomicStoreTagged_Smi(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedSigned(),
            atomic_memory_order::kSeqCst,
        );
        AtomicLoadStoreCodegenTest::AtomicStoreTagged_HeapObject(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::TaggedPointer(),
            atomic_memory_order::kSeqCst,
        );
        AtomicLoadStoreCodegenTest::AtomicStoreTagged_Object(
            this as *mut AtomicLoadStoreCodegenTest,
            MachineType::AnyTagged(),
            atomic_memory_order::kSeqCst,
        );
    }
}

pub static AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_test_info_() {
    *AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a25);
        string::ctor_0(t_1.p(), c"AtomicLoadStoreCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SeqCstStoreTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            GetTypeId_AtomicLoadStoreCodegenTest(),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<AtomicLoadStoreCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/atomic-load-store-codegen-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_2a25::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test>>(
                    TestFactoryImpl::<AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test>::internal_new_3c620(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicLoadStoreCodegenTest_SeqCstStoreTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AtomicLoadStoreCodegenTest::dtor(this as *mut AtomicLoadStoreCodegenTest); }
}
