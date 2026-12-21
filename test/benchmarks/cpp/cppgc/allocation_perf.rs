// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/allocation_perf.cc

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected;
use crate::include::cppgc::heap_consistency::NoGarbageCollectionScope;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::globals::LARGE_OBJECT_SIZE_THRESHOLD;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::memory::{
    make_unique_allocate_large_benchmark, make_unique_allocate_tiny_benchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TinyObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateTinyBenchmark {
    pub base: BenchmarkWithHeap,
}

rt::derives!(AllocateTinyBenchmark, base: BenchmarkWithHeap);

impl AllocateTinyBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        rt::object!(no_gc = NoGarbageCollectionScope::construct(Heap::from_mut(self.heap()).base_heap_handle.p()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = make_garbage_collected::<TinyObject>(self.heap().get_allocation_handle());
            do_not_optimize(result.p());
            begin.inc();
        }
        st.set_bytes_processed(st.iterations().wrapping_mul(size_of::<TinyObject>() as isize));
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AllocateTinyBenchmarkVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BenchmarkWithHeap::destroy(self); }
}

pub static BENCHMARK_UNIQ_2_ALLOCATE_TINY_BENCHMARK: rt::Late<Ptr<Benchmark>> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_allocate_tiny_benchmark() {
    *BENCHMARK_UNIQ_2_ALLOCATE_TINY_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_allocate_tiny_benchmark()).0,
        )))
    };
}

impl AllocateTinyBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ALLOCATE_TINY_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(&mut rt::scoped(string::with_value(c"Allocate/Tiny".p(), rt::zeroed!(allocator<i8>))).0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateTinyBenchmarkVtable {
    pub destroy: unsafe fn(*mut AllocateTinyBenchmark),
    pub delete: unsafe fn(*mut AllocateTinyBenchmark),
    pub run: unsafe fn(*mut AllocateTinyBenchmark, *mut State),
    pub set_up: unsafe fn(*mut AllocateTinyBenchmark, *const State),
    pub tear_down: unsafe fn(*mut AllocateTinyBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut AllocateTinyBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut AllocateTinyBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut AllocateTinyBenchmark, *mut State),
}

pub static ALLOCATE_TINY_BENCHMARK_VTABLE: rt::Const<(rt::VTable<AllocateTinyBenchmarkVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocateTinyBenchmarkVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
            set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
            tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
            set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).set_up(Ptr::new(p1)) },
            tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).tear_down(Ptr::new(p1)) },
            benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObject {
    pub padding: [i8; LARGE_OBJECT_SIZE_THRESHOLD + 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateLargeBenchmark {
    pub base: BenchmarkWithHeap,
}

rt::derives!(AllocateLargeBenchmark, base: BenchmarkWithHeap);

impl AllocateLargeBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        rt::object!(no_gc = NoGarbageCollectionScope::construct(Heap::from_mut(self.heap()).base_heap_handle.p()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = make_garbage_collected::<LargeObject>(self.heap().get_allocation_handle());
            do_not_optimize(result.p());
            begin.inc();
        }
        st.set_bytes_processed(st.iterations().wrapping_mul(size_of::<LargeObject>() as isize));
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AllocateLargeBenchmarkVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BenchmarkWithHeap::destroy(self); }
}

pub static BENCHMARK_UNIQ_3_ALLOCATE_LARGE_BENCHMARK: rt::Late<Ptr<Benchmark>> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_allocate_large_benchmark() {
    *BENCHMARK_UNIQ_3_ALLOCATE_LARGE_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_allocate_large_benchmark()).0,
        )))
    };
}

impl AllocateLargeBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ALLOCATE_LARGE_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(c"Allocate/Large".p(), rt::zeroed!(allocator<i8>))).0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateLargeBenchmarkVtable {
    pub destroy: unsafe fn(*mut AllocateLargeBenchmark),
    pub delete: unsafe fn(*mut AllocateLargeBenchmark),
    pub run: unsafe fn(*mut AllocateLargeBenchmark, *mut State),
    pub set_up: unsafe fn(*mut AllocateLargeBenchmark, *const State),
    pub tear_down: unsafe fn(*mut AllocateLargeBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut AllocateLargeBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut AllocateLargeBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut AllocateLargeBenchmark, *mut State),
}

pub static ALLOCATE_LARGE_BENCHMARK_VTABLE: rt::Const<(rt::VTable<AllocateLargeBenchmarkVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocateLargeBenchmarkVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
            set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
            tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
            set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).set_up(Ptr::new(p1)) },
            tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).tear_down(Ptr::new(p1)) },
            benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
        },
    },));
