// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/benchmark_utils.cc, test/benchmarks/cpp/cppgc/benchmark_utils.h

use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::memory::{default_delete, make_shared_2, shared_ptr, unique_ptr};
use crate::src::heap::cppgc_internal::platform::{initialize_process, shutdown_process};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Fixture;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithHeap {
    pub base: Fixture,
    pub heap: unique_ptr<Heap, default_delete<Heap>>,
}

impl BenchmarkWithHeap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Fixture::construct(this as *mut Fixture);
        (*this).base.base.vptr = rt::table!(BENCHMARK_WITH_HEAP_VTABLE);
        (*this).heap = unique_ptr::<Heap, default_delete<Heap>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(BENCHMARK_WITH_HEAP_VTABLE);
        unique_ptr::<Heap, default_delete<Heap>>::destroy::<(), (), ()>(&raw mut (*this).heap);
        Fixture::destroy(this as *mut Fixture);
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self, state: *mut State) {
        {
            rt::temp!(t, shared_ptr<TestPlatform>);
            rt::temp!(t_2, HeapOptions);
            rt::temp!(t_3, unique_ptr<Heap, default_delete<Heap>>);
            *t.p() = Self::get_platform();
            *t_3.p() = Heap::create(<shared_ptr<Platform>>::from_shared_ptr_test_platform(t.live()), {
                HeapOptions::default(t_2.p());
                t_2.live()
            });
            unique_ptr::<Heap, default_delete<Heap>>::assign_move::<(), (), ()>(&raw mut (*this).heap, t_3.live());
        }
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self, state: *mut State) {
        unique_ptr::<Heap, default_delete<Heap>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).heap,
            std::ptr::null_mut::<Heap>(),
        );
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap.get() }

    #[inline]
    pub unsafe fn get_platform() -> shared_ptr<TestPlatform> {
        <shared_ptr<TestPlatform>>::new_copy(*BENCHMARK_WITH_HEAP_PLATFORM.p())
    }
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
        type_info: std::ptr::null(),
        slots: BenchmarkWithHeapVtable {
            destroy: BenchmarkWithHeap::destroy,
            delete: |p0| unsafe {
                BenchmarkWithHeap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: BenchmarkWithHeap::set_up,
            tear_down_2: BenchmarkWithHeap::tear_down,
            benchmark_case: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static BENCHMARK_WITH_HEAP_PLATFORM: rt::Global<shared_ptr<TestPlatform>> = rt::Global::zeroed();

pub unsafe fn start_benchmark_with_heap_platform() {
    rt::at_exit!(BENCHMARK_WITH_HEAP_PLATFORM.p());
}

impl BenchmarkWithHeap {
    pub unsafe fn initialize_process() {
        <shared_ptr<TestPlatform>>::assign_move(
            BENCHMARK_WITH_HEAP_PLATFORM.p(),
            &mut rt::scoped(make_shared_2::<TestPlatform>()).0,
        );
        initialize_process(
            DefaultPlatform::get_page_allocator((*BENCHMARK_WITH_HEAP_PLATFORM.p()).arrow() as *mut DefaultPlatform),
            0,
        );
    }

    pub unsafe fn shutdown_process() {
        shutdown_process();
        <shared_ptr<TestPlatform>>::reset(BENCHMARK_WITH_HEAP_PLATFORM.p());
    }
}
