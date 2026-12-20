// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/benchmark_utils.cc, test/benchmarks/cpp/cppgc/benchmark_utils.h

use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::heap::{Heap, Heap_HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Heap_f7447;
use crate::src::heap::cppgc_internal::platform::{InitializeProcess, ShutdownProcess};
use crate::test_::shared::copies::lib::__memory::shared_ptr::make_shared_TestPlatform_0;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Fixture;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;

// static
pub static BenchmarkWithHeap_platform_: rt::Global<shared_ptr<TestPlatform, *mut TestPlatform>> = rt::Global::zeroed();

pub unsafe fn start_BenchmarkWithHeap_platform_() {
    rt::at_exit!(BenchmarkWithHeap_platform_.p());
}

impl BenchmarkWithHeap {
    // static
    pub unsafe fn InitializeProcess() {
        shared_ptr::<TestPlatform, *mut TestPlatform>::__Cr_op_assign_T_9eac1(
            BenchmarkWithHeap_platform_.p(),
            &mut rt::scoped(make_shared_TestPlatform_0()).0,
        );
        let this_1 = (*BenchmarkWithHeap_platform_.p()).op_arrow() as *mut DefaultPlatform;
        InitializeProcess(DefaultPlatform::GetPageAllocator(this_1), 0);
    }

    // static
    pub unsafe fn ShutdownProcess() {
        ShutdownProcess();
        shared_ptr::<TestPlatform, *mut TestPlatform>::reset(BenchmarkWithHeap_platform_.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithHeap {
    pub base: Fixture,
    pub heap_: __Cr_unique_ptr_Heap_f7447,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkWithHeap_vtable {
    pub destroy: unsafe fn(*mut BenchmarkWithHeap),
    pub delete: unsafe fn(*mut BenchmarkWithHeap),
    pub Run: unsafe fn(*mut BenchmarkWithHeap, *mut State),
    pub SetUp: unsafe fn(*mut BenchmarkWithHeap, *const State),
    pub TearDown: unsafe fn(*mut BenchmarkWithHeap, *const State),
    pub SetUp_2: unsafe fn(*mut BenchmarkWithHeap, *mut State),
    pub TearDown_2: unsafe fn(*mut BenchmarkWithHeap, *mut State),
    pub BenchmarkCase: unsafe fn(*mut BenchmarkWithHeap, *mut State),
}

pub static BenchmarkWithHeap_VTABLE: rt::Const<(rt::VTable<BenchmarkWithHeap_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BenchmarkWithHeap_vtable {
            destroy: BenchmarkWithHeap::dtor,
            delete: |p0| unsafe {
                BenchmarkWithHeap::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: BenchmarkWithHeap::SetUp,
            TearDown_2: BenchmarkWithHeap::TearDown,
            BenchmarkCase: |p0, p1| rt::pure_virtual(),
        },
    },));

impl BenchmarkWithHeap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Fixture::ctor(this as *mut Fixture);
        (*this).base.base.vptr = &raw const BenchmarkWithHeap_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = __Cr_unique_ptr_Heap_f7447::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const BenchmarkWithHeap_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Heap_f7447::__Cr_dtor_76a6f(&raw mut (*this).heap_);
        Fixture::dtor(this as *mut Fixture);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self, state: *mut State) {
        {
            rt::temp!(t_2, shared_ptr<TestPlatform, *mut TestPlatform>);
            rt::temp!(t_1, Heap_HeapOptions);
            rt::temp!(t_3, __Cr_unique_ptr_Heap_f7447);
            *t_2.p() = Self::GetPlatform();
            *t_3.p() = Heap::Create(shared_ptr::<Platform, *mut Platform>::new_TestPlatform_0_418(t_2.live()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            });
            __Cr_unique_ptr_Heap_f7447::op_assign_unique_ptr_Heap_ref(&raw mut (*this).heap_, t_3.live());
        }
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self, state: *mut State) {
        __Cr_unique_ptr_Heap_f7447::__Cr_reset_Heap_ptr_b79c7(&raw mut (*this).heap_, std::ptr::null_mut::<Heap>());
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_.get() }

    #[inline]
    pub unsafe fn GetPlatform() -> shared_ptr<TestPlatform, *mut TestPlatform> {
        shared_ptr::<TestPlatform, *mut TestPlatform>::__Cr_new_T_d58d3(*BenchmarkWithHeap_platform_.p())
    }
}
