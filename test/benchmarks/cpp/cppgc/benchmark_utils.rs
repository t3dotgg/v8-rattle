// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/benchmark_utils.cc, test/benchmarks/cpp/cppgc/benchmark_utils.h

use std::ptr;
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::memory::{default_delete, make_shared, shared_ptr, unique_ptr};
use crate::src::heap::cppgc_internal::platform::{initialize_process, shutdown_process};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Fixture;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithHeap {
    pub base: Fixture,
    pub heap: unique_ptr<Heap, default_delete<Heap>>,
}

rt::derives!(BenchmarkWithHeap, base: Fixture);

impl BenchmarkWithHeap {
    #[inline]
    pub unsafe fn construct(&self) {
        Fixture::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BENCHMARK_WITH_HEAP_VTABLE));
        self.m().heap = unique_ptr::<Heap, default_delete<Heap>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BENCHMARK_WITH_HEAP_VTABLE));
        self.heap.destroy::<(), (), (), ()>();
        Fixture::destroy(self);
    }

    #[inline]
    pub unsafe fn set_up(&self, state: Ptr<State>) {
        rt::scoped!(shared_ptr<TestPlatform>, t = Self::get_platform());
        let a = <shared_ptr<Platform>>::from_shared_ptr(t.p());
        rt::object!(t_2 = HeapOptions::default());
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, t_3 = Heap::create(a, t_2));
        self.heap.assign_move::<(), (), ()>(t_3.p());
    }

    #[inline]
    pub unsafe fn tear_down(&self, state: Ptr<State>) { self.heap.reset::<(), (), (), ()>(Ptr::null()); }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap.get() }

    #[inline]
    pub unsafe fn get_platform() -> shared_ptr<TestPlatform> { shared_ptr::new_copy(*BENCHMARK_WITH_HEAP_PLATFORM.p()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithHeapVtable {
    pub destroy: unsafe fn(*mut BenchmarkWithHeap),
    pub delete: unsafe fn(*mut BenchmarkWithHeap),
    pub run: unsafe fn(*mut BenchmarkWithHeap, *mut State),
    pub set_up: unsafe fn(*mut BenchmarkWithHeap, *const State),
    pub tear_down: unsafe fn(*mut BenchmarkWithHeap, *const State),
    pub set_up_2: unsafe fn(*mut BenchmarkWithHeap, *mut State),
    pub tear_down_2: unsafe fn(*mut BenchmarkWithHeap, *mut State),
    pub benchmark_case: unsafe fn(*mut BenchmarkWithHeap, *mut State),
}

pub static BENCHMARK_WITH_HEAP_VTABLE: rt::Const<(rt::VTable<BenchmarkWithHeapVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BenchmarkWithHeapVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
            set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
            tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
            set_up_2: |p0, p1| unsafe { (*p0).set_up(Ptr::new(p1)) },
            tear_down_2: |p0, p1| unsafe { (*p0).tear_down(Ptr::new(p1)) },
            benchmark_case: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static BENCHMARK_WITH_HEAP_PLATFORM: rt::Global<shared_ptr<TestPlatform>> = rt::Global::zeroed();

pub unsafe fn start_benchmark_with_heap_platform() {
    rt::at_exit!(BENCHMARK_WITH_HEAP_PLATFORM.p());
}

impl BenchmarkWithHeap {
    pub unsafe fn initialize_process() {
        BENCHMARK_WITH_HEAP_PLATFORM.p().assign_move(Ptr::to(&mut rt::scoped(make_shared::<TestPlatform>()).0));
        initialize_process(BENCHMARK_WITH_HEAP_PLATFORM.p().get_page_allocator(), 0);
    }

    pub unsafe fn shutdown_process() {
        shutdown_process();
        BENCHMARK_WITH_HEAP_PLATFORM.p().reset();
    }
}
