// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/allocation_perf.cc

use crate::include::cppgc::heap_consistency::NoGarbageCollectionScope;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::allocation::{
    MakeGarbageCollected_LargeObject, MakeGarbageCollected_TinyObject,
};
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__memory::unique_ptr::{
    make_unique_Allocate_Large_Benchmark_0, make_unique_Allocate_Tiny_Benchmark_0,
};
use crate::test_::benchmarks::cpp::cppgc::copies::third_party::google_benchmark_chrome::src::include::benchmark::utils::{
    DoNotOptimize_LargeObject_ptr, DoNotOptimize_TinyObject_ptr,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{
    State, State_StateIterator, State_StateIterator_Value,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::RegisterBenchmarkInternal;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TinyObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocate_Tiny_Benchmark {
    pub base: BenchmarkWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocate_Tiny_Benchmark_vtable {
    pub destroy: unsafe fn(*mut Allocate_Tiny_Benchmark),
    pub delete: unsafe fn(*mut Allocate_Tiny_Benchmark),
    pub Run: unsafe fn(*mut Allocate_Tiny_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut Allocate_Tiny_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut Allocate_Tiny_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut Allocate_Tiny_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut Allocate_Tiny_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut Allocate_Tiny_Benchmark, *mut State),
}

pub static Allocate_Tiny_Benchmark_VTABLE: rt::Const<(rt::VTable<Allocate_Tiny_Benchmark_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Allocate_Tiny_Benchmark_vtable {
            destroy: Allocate_Tiny_Benchmark::dtor,
            delete: |p0| unsafe {
                Allocate_Tiny_Benchmark::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: |p0, p1| unsafe { BenchmarkWithHeap::SetUp(p0 as *mut BenchmarkWithHeap, p1) },
            TearDown_2: |p0, p1| unsafe { BenchmarkWithHeap::TearDown(p0 as *mut BenchmarkWithHeap, p1) },
            BenchmarkCase: Allocate_Tiny_Benchmark::BenchmarkCase,
        },
    },));

impl Allocate_Tiny_Benchmark {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithHeap::ctor(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = &raw const Allocate_Tiny_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"Allocate/Tiny".as_ptr(), rt::zeroed!(allocator_i8));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let mut no_gc = rt::room!(NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            &raw mut no_gc,
            &raw mut (*Heap::internal_From_Heap_ptr_ec67b(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc = rt::guard(&raw mut no_gc);
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let unused_: State_StateIterator_Value = begin_1.op_deref();
            let mut result = MakeGarbageCollected_TinyObject(crate::include::cppgc::heap::Heap::GetAllocationHandle(
                BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap),
            ));
            DoNotOptimize_TinyObject_ptr(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
        State::SetBytesProcessed(st, (State::iterations(st) as usize).wrapping_mul(size_of::<TinyObject>()) as isize);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BenchmarkWithHeap::dtor(this as *mut BenchmarkWithHeap); }
}

pub static benchmark_uniq_2Allocate_Tiny_Benchmark: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2Allocate_Tiny_Benchmark() {
    *benchmark_uniq_2Allocate_Tiny_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::new_099e(
            &mut rt::scoped(make_unique_Allocate_Tiny_Benchmark_0()).0,
        ))
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObject {
    pub padding: [i8; 65537],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocate_Large_Benchmark {
    pub base: BenchmarkWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocate_Large_Benchmark_vtable {
    pub destroy: unsafe fn(*mut Allocate_Large_Benchmark),
    pub delete: unsafe fn(*mut Allocate_Large_Benchmark),
    pub Run: unsafe fn(*mut Allocate_Large_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut Allocate_Large_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut Allocate_Large_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut Allocate_Large_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut Allocate_Large_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut Allocate_Large_Benchmark, *mut State),
}

pub static Allocate_Large_Benchmark_VTABLE: rt::Const<(rt::VTable<Allocate_Large_Benchmark_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Allocate_Large_Benchmark_vtable {
            destroy: Allocate_Large_Benchmark::dtor,
            delete: |p0| unsafe {
                Allocate_Large_Benchmark::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: |p0, p1| unsafe { BenchmarkWithHeap::SetUp(p0 as *mut BenchmarkWithHeap, p1) },
            TearDown_2: |p0, p1| unsafe { BenchmarkWithHeap::TearDown(p0 as *mut BenchmarkWithHeap, p1) },
            BenchmarkCase: Allocate_Large_Benchmark::BenchmarkCase,
        },
    },));

impl Allocate_Large_Benchmark {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithHeap::ctor(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = &raw const Allocate_Large_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"Allocate/Large".as_ptr(), rt::zeroed!(allocator_i8));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let mut no_gc = rt::room!(NoGarbageCollectionScope);
        NoGarbageCollectionScope::ctor(
            &raw mut no_gc,
            &raw mut (*Heap::internal_From_Heap_ptr_ec67b(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)))
                .base_HeapBase
                .base_HeapHandle,
        );
        let _no_gc = rt::guard(&raw mut no_gc);
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let unused_: State_StateIterator_Value = begin_1.op_deref();
            let mut result = MakeGarbageCollected_LargeObject(crate::include::cppgc::heap::Heap::GetAllocationHandle(
                BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap),
            ));
            DoNotOptimize_LargeObject_ptr(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
        State::SetBytesProcessed(st, (State::iterations(st) as usize).wrapping_mul(size_of::<LargeObject>()) as isize);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BenchmarkWithHeap::dtor(this as *mut BenchmarkWithHeap); }
}

pub static benchmark_uniq_3Allocate_Large_Benchmark: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3Allocate_Large_Benchmark() {
    *benchmark_uniq_3Allocate_Large_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::new_ac25(
            &mut rt::scoped(make_unique_Allocate_Large_Benchmark_0()).0,
        ))
    };
}
