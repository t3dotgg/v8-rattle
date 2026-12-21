// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/benchmark-utils.cc, test/benchmarks/cpp/benchmark-utils.h

use std::ptr;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_platform::Platform;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::vector::VectorCustomSpaceBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::platform::shutdown_process;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Fixture;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(BenchmarkWithIsolate, base: Fixture);

impl BenchmarkWithIsolate {
    #[inline]
    pub unsafe fn construct(&self) {
        Fixture::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BENCHMARK_WITH_ISOLATE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Fixture::destroy(self); }

    #[inline(always)]
    pub unsafe fn v8_isolate(&self) -> Ptr<Isolate> { *V8_ISOLATE.p() }

    #[inline(always)]
    pub unsafe fn allocation_handle(&self) -> Ptr<AllocationHandle> {
        (*V8_ISOLATE.p()).get_cpp_heap().get_allocation_handle()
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
        type_info: ptr::null(),
        slots: BenchmarkWithIsolateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
            set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
            tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
            set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up_mut(Ptr::new(p1)) },
            tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down_mut(Ptr::new(p1)) },
            benchmark_case: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static BENCHMARK_WITH_ISOLATE_PLATFORM: rt::Global<Ptr<Platform>> = rt::Global::zeroed();

pub static V8_ISOLATE: rt::Global<Ptr<Isolate>> = rt::Global::zeroed();

pub static V8_AB_ALLOCATOR: rt::Global<Ptr<ArrayBufferAllocator>> = rt::Global::zeroed();

impl BenchmarkWithIsolate {
    pub unsafe fn initialize_process() {
        V8::set_flags_from_string(c"--allow-natives-syntax".p());
        *BENCHMARK_WITH_ISOLATE_PLATFORM.p().m() = Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        )
        .release();
        V8::initialize_platform(*BENCHMARK_WITH_ISOLATE_PLATFORM.p());
        V8::initialize();
        *V8_AB_ALLOCATOR.p().m() = ArrayBufferAllocator::new_default_allocator();
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, heap = CppHeap::create(*BENCHMARK_WITH_ISOLATE_PLATFORM.p(), Ptr::to(&mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0)));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = *V8_AB_ALLOCATOR.p();
        create_params.m().cpp_heap = heap.release();
        *V8_ISOLATE.p().m() = Isolate::make(create_params);
        (*V8_ISOLATE.p()).enter();
    }

    pub unsafe fn shutdown_process() {
        (*V8_ISOLATE.p()).exit();
        (*V8_ISOLATE.p()).dispose();
        shutdown_process();
        V8::dispose();
        V8::dispose_platform();
        let p = *V8_AB_ALLOCATOR.p();
        if !p.is_null() {
            p.delete();
        }
    }
}
