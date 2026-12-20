// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/benchmark-utils.cc, test/benchmarks/cpp/benchmark-utils.h

use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_platform::Platform;
use crate::lib::memory::{UniquePtrCppHeap, UniquePtrPlatform, UniquePtrTracingController};
use crate::lib::vector::VectorCustomSpaceBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::platform::shutdown_process;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Fixture;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;

pub const EMBEDDER_ID: u16 = 0;

pub const TYPE_OFFSET: usize = 0;

pub const INSTANCE_OFFSET: usize = 1;

/// BenchmarkWithIsolate is a basic benchmark fixture that sets up the process
/// with a single Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithIsolate {
    pub base: Fixture,
}

impl BenchmarkWithIsolate {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Fixture::construct(this as *mut Fixture);
        (*this).base.base.vptr = &raw const BENCHMARK_WITH_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Fixture::destroy(this as *mut Fixture); }

    #[inline(always)]
    pub unsafe fn v8_isolate(this: *mut Self) -> *mut Isolate { *V8_ISOLATE.p() }

    #[inline(always)]
    pub unsafe fn allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        CppHeap::get_allocation_handle(Isolate::get_cpp_heap(*V8_ISOLATE.p()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithIsolateVtable {
    pub destroy: unsafe fn(*mut BenchmarkWithIsolate),
    pub delete: unsafe fn(*mut BenchmarkWithIsolate),
    pub run: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
    pub set_up: unsafe fn(*mut BenchmarkWithIsolate, *const State),
    pub tear_down: unsafe fn(*mut BenchmarkWithIsolate, *const State),
    pub set_up_2: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
    pub tear_down_2: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
    pub benchmark_case: unsafe fn(*mut BenchmarkWithIsolate, *mut State),
}

pub static BENCHMARK_WITH_ISOLATE_VTABLE: rt::Const<(rt::VTable<BenchmarkWithIsolateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BenchmarkWithIsolateVtable {
            destroy: BenchmarkWithIsolate::destroy,
            delete: |p0| unsafe {
                BenchmarkWithIsolate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: |p0, p1| unsafe { Fixture::set_up_ref(p0 as *mut Fixture, p1) },
            tear_down_2: |p0, p1| unsafe { Fixture::tear_down_ref(p0 as *mut Fixture, p1) },
            benchmark_case: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static BENCHMARK_WITH_ISOLATE_PLATFORM: rt::Global<*mut Platform> = rt::Global::zeroed();

pub static V8_ISOLATE: rt::Global<*mut Isolate> = rt::Global::zeroed();

pub static V8_AB_ALLOCATOR: rt::Global<*mut ArrayBufferAllocator> = rt::Global::zeroed();

impl BenchmarkWithIsolate {
    pub unsafe fn initialize_process() {
        V8::set_flags_from_string(c"--allow-natives-syntax".as_ptr());
        *BENCHMARK_WITH_ISOLATE_PLATFORM.p() = UniquePtrPlatform::release(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        V8::initialize_platform(*BENCHMARK_WITH_ISOLATE_PLATFORM.p());
        V8::initialize();
        *V8_AB_ALLOCATOR.p() = ArrayBufferAllocator::new_default_allocator();
        rt::scoped!(
            UniquePtrCppHeap,
            heap = CppHeap::create(
                *BENCHMARK_WITH_ISOLATE_PLATFORM.p(),
                &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0
            )
        );
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = *V8_AB_ALLOCATOR.p();
        (*create_params).cpp_heap = UniquePtrCppHeap::release(&raw mut heap);
        *V8_ISOLATE.p() = Isolate::make(create_params);
        Isolate::enter(*V8_ISOLATE.p());
    }

    pub unsafe fn shutdown_process() {
        Isolate::exit(*V8_ISOLATE.p());
        Isolate::dispose(*V8_ISOLATE.p());
        shutdown_process();
        V8::dispose();
        V8::dispose_platform();
        let p = *V8_AB_ALLOCATOR.p();
        if !p.is_null() {
            ((**(p as *const *const ArrayBufferAllocatorVtable)).delete)(p);
        }
    }
}
