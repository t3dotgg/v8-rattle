// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/benchmark-utils.cc, test/benchmarks/cpp/benchmark-utils.h

use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::include::v8_platform::Platform;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CppHeap_ec652, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3,
};
use crate::src::copies::lib::__vector::vector::vector_unique_ptr_CustomSpaceBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::platform::ShutdownProcess;
use crate::src::libplatform::default_platform::NewDefaultPlatform;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Fixture;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;

// static
pub static BenchmarkWithIsolate_platform_: rt::Global<*mut Platform> = rt::Global::zeroed();

// static
pub static BenchmarkWithIsolate_v8_isolate_: rt::Global<*mut Isolate> = rt::Global::zeroed();

// static
pub static BenchmarkWithIsolate_v8_ab_allocator_: rt::Global<*mut ArrayBuffer_Allocator> = rt::Global::zeroed();

impl BenchmarkWithIsolate {
    // static
    pub unsafe fn InitializeProcess() {
        V8::SetFlagsFromString(c"--allow-natives-syntax".as_ptr());
        *BenchmarkWithIsolate_platform_.p() = __Cr_unique_ptr_Platform_41566::release(
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kDisabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        V8::InitializePlatform(*BenchmarkWithIsolate_platform_.p());
        V8::Initialize();
        *BenchmarkWithIsolate_v8_ab_allocator_.p() = ArrayBuffer_Allocator::NewDefaultAllocator();
        let mut heap = CppHeap::Create(
            *BenchmarkWithIsolate_platform_.p(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = *BenchmarkWithIsolate_v8_ab_allocator_.p();
        (*create_params).cpp_heap = __Cr_unique_ptr_CppHeap_ec652::release(&raw mut heap);
        *BenchmarkWithIsolate_v8_isolate_.p() = Isolate::New(create_params);
        Isolate::Enter(*BenchmarkWithIsolate_v8_isolate_.p());
    }

    // static
    pub unsafe fn ShutdownProcess() {
        Isolate::Exit(*BenchmarkWithIsolate_v8_isolate_.p());
        Isolate::Dispose(*BenchmarkWithIsolate_v8_isolate_.p());
        ShutdownProcess();
        V8::Dispose();
        V8::DisposePlatform();
        let p_1 = *BenchmarkWithIsolate_v8_ab_allocator_.p();
        if !p_1.is_null() {
            ((**(p_1 as *const *const ArrayBuffer_Allocator_vtable)).delete)(p_1);
        }
    }
}

pub const kEmbedderId: u16 = 0;

pub const kTypeOffset: usize = 0;

pub const kInstanceOffset: usize = 1;

// BenchmarkWithIsolate is a basic benchmark fixture that sets up the process
// with a single Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithIsolate {
    pub base: Fixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithIsolate_vtable {
    pub destroy: unsafe fn(*mut BenchmarkWithIsolate),
    pub delete: unsafe fn(*mut BenchmarkWithIsolate),
    pub Run: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
    pub SetUp: unsafe fn(*mut BenchmarkWithIsolate, *const State),
    pub TearDown: unsafe fn(*mut BenchmarkWithIsolate, *const State),
    pub SetUp_2: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
    pub TearDown_2: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
    pub BenchmarkCase: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
}

pub static BenchmarkWithIsolate_VTABLE: rt::Const<(rt::VTable<BenchmarkWithIsolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BenchmarkWithIsolate_vtable {
            destroy: BenchmarkWithIsolate::dtor,
            delete: |p0| unsafe {
                BenchmarkWithIsolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_c10b1(p0 as *mut Fixture, p1) },
            TearDown_2: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_1a620(p0 as *mut Fixture, p1) },
            BenchmarkCase: |p0, p1| rt::pure_virtual(),
        },
    },));

impl BenchmarkWithIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Fixture::ctor(this as *mut Fixture);
        (*this).base.base.vptr = &raw const BenchmarkWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Fixture::dtor(this as *mut Fixture); }

    #[inline(always)]
    pub unsafe fn v8_isolate(this: *mut Self) -> *mut Isolate { *BenchmarkWithIsolate_v8_isolate_.p() }

    #[inline(always)]
    pub unsafe fn allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        CppHeap::GetAllocationHandle(Isolate::GetCppHeap(*BenchmarkWithIsolate_v8_isolate_.p()))
    }
}
