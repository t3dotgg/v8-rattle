// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/allocation_perf.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, make_garbage_collected_allocation_handle,
    make_garbage_collected_allocation_handle_4,
};
use crate::include::cppgc::heap_consistency::NoGarbageCollectionScope;
use crate::lib::memory::{Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::string::string;
use crate::src::base::lazy_instance::Construct;
use crate::src::heap::cppgc_internal::globals::LARGE_OBJECT_SIZE_THRESHOLD;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, StateIterator};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;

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

impl AllocateTinyBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        rt::object!(
            no_gc = NoGarbageCollectionScope::construct(
                &raw mut (*Heap::from_mut(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)))
                    .base_heap_base
                    .base_heap_handle
            )
        );
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = make_garbage_collected_allocation_handle::<
                TinyObject,
                AllocationDispatcher<TinyObject, { CanContainMixins::No as i32 }>,
                0,
            >(heap::Heap::get_allocation_handle(BenchmarkWithHeap::heap(
                this as *const BenchmarkWithHeap,
            )));
            do_not_optimize::<*mut TinyObject>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
        State::set_bytes_processed(st, State::iterations(st).wrapping_mul(size_of::<TinyObject>() as isize));
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AllocateTinyBenchmarkVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BenchmarkWithHeap::destroy(this as *mut BenchmarkWithHeap); }
}

pub static BENCHMARK_UNIQ_2_ALLOCATE_TINY_BENCHMARK: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_allocate_tiny_benchmark() {
    *BENCHMARK_UNIQ_2_ALLOCATE_TINY_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<AllocateTinyBenchmark, default_delete<AllocateTinyBenchmark>>,
            AllocateTinyBenchmark,
        >(&mut rt::scoped(make_unique_2::<AllocateTinyBenchmark>()).0))
    };
}

rt::forward!(AllocateTinyBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(AllocateTinyBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl AllocateTinyBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithHeap::construct(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(ALLOCATE_TINY_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"Allocate/Tiny".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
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
        type_info: std::ptr::null(),
        slots: AllocateTinyBenchmarkVtable {
            destroy: AllocateTinyBenchmark::destroy,
            delete: |p0| unsafe {
                AllocateTinyBenchmark::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: |p0, p1| unsafe { BenchmarkWithHeap::set_up(p0 as *mut BenchmarkWithHeap, p1) },
            tear_down_2: |p0, p1| unsafe { BenchmarkWithHeap::tear_down(p0 as *mut BenchmarkWithHeap, p1) },
            benchmark_case: AllocateTinyBenchmark::benchmark_case,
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

impl AllocateLargeBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        rt::object!(
            no_gc = NoGarbageCollectionScope::construct(
                &raw mut (*Heap::from_mut(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)))
                    .base_heap_base
                    .base_heap_handle
            )
        );
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = make_garbage_collected_allocation_handle_4::<
                LargeObject,
                AllocationDispatcher<LargeObject, { CanContainMixins::No as i32 }>,
                0,
            >(heap::Heap::get_allocation_handle(BenchmarkWithHeap::heap(
                this as *const BenchmarkWithHeap,
            )));
            do_not_optimize::<*mut LargeObject>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
        State::set_bytes_processed(st, State::iterations(st).wrapping_mul(size_of::<LargeObject>() as isize));
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AllocateLargeBenchmarkVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BenchmarkWithHeap::destroy(this as *mut BenchmarkWithHeap); }
}

pub static BENCHMARK_UNIQ_3_ALLOCATE_LARGE_BENCHMARK: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_allocate_large_benchmark() {
    *BENCHMARK_UNIQ_3_ALLOCATE_LARGE_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<AllocateLargeBenchmark, default_delete<AllocateLargeBenchmark>>,
            AllocateLargeBenchmark,
        >(&mut rt::scoped(make_unique_2::<AllocateLargeBenchmark>()).0))
    };
}

rt::forward!(AllocateLargeBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(AllocateLargeBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl AllocateLargeBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithHeap::construct(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(ALLOCATE_LARGE_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"Allocate/Large".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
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
        type_info: std::ptr::null(),
        slots: AllocateLargeBenchmarkVtable {
            destroy: AllocateLargeBenchmark::destroy,
            delete: |p0| unsafe {
                AllocateLargeBenchmark::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: |p0, p1| unsafe { BenchmarkWithHeap::set_up(p0 as *mut BenchmarkWithHeap, p1) },
            tear_down_2: |p0, p1| unsafe { BenchmarkWithHeap::tear_down(p0 as *mut BenchmarkWithHeap, p1) },
            benchmark_case: AllocateLargeBenchmark::benchmark_case,
        },
    },));
