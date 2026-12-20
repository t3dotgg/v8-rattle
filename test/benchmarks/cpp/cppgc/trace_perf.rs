// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/trace_perf.cc

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{BasicMember_GCedWithMixin_bac0, BasicMember_Mixin_861e};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::allocation::{
    MakeGarbageCollected_GCedWithMixin, MakeGarbageCollected_Holder_GCedWithMixin_ptr,
};
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__memory::unique_ptr::{
    make_unique_Trace_Dynamic_Benchmark_0, make_unique_Trace_Static_Benchmark_0,
};
use crate::test_::benchmarks::cpp::cppgc::copies::lib::source_location::{
    __Cr_source_location___impl_value_e06e2, __Cr_source_location___impl_value_f82eb,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, State_StateIterator};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::RegisterBenchmarkInternal;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_vtable {
    pub Trace: unsafe fn(*const GCed, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: *const rt::Table,
}

pub static GCed_VTABLE: rt::Const<(rt::VTable<GCed_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable { Trace: GCed::Trace },
},));

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GCed_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload_vtable {
    pub DummyGetter: unsafe fn(*mut OtherPayload) -> *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload {
    pub vptr: *const rt::Table,
}

pub static OtherPayload_VTABLE: rt::Const<(rt::VTable<OtherPayload_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherPayload_vtable { DummyGetter: OtherPayload::DummyGetter },
},));

impl OtherPayload {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const OtherPayload_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn DummyGetter(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin_vtable {
    pub Trace: unsafe fn(*const Mixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

pub static Mixin_VTABLE: rt::Const<(rt::VTable<Mixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mixin_vtable { Trace: Mixin::Trace },
},));

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const Mixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin_vtable {
    pub Trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_GCed: GCed,
    pub base_OtherPayload: OtherPayload,
    pub base_Mixin: Mixin,
}

pub static GCedWithMixin_VTABLE: rt::Const<(
    rt::VTable<GCedWithMixin_vtable>,
    rt::VTable<OtherPayload_vtable>,
    rt::VTable<Mixin_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedWithMixin_vtable { Trace: GCedWithMixin::Trace },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedWithMixin, base_OtherPayload) as isize),
        type_info: std::ptr::null(),
        slots: OtherPayload_vtable { DummyGetter: |p0| unsafe { OtherPayload::DummyGetter(p0) } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedWithMixin, base_Mixin) as isize),
        type_info: std::ptr::null(),
        slots: Mixin_vtable {
            Trace: |p0, p1| unsafe {
                GCedWithMixin::Trace(
                    (p0 as *const u8).sub(offset_of!(GCedWithMixin, base_Mixin)) as *const GCedWithMixin,
                    p1,
                )
            },
        },
    },
));

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base_GCed: GCed::new(), base_OtherPayload: OtherPayload::new(), base_Mixin: Mixin::new() };
        this.base_GCed.vptr = &raw const GCedWithMixin_VTABLE.0.0.slots as *const rt::Table;
        this.base_OtherPayload.vptr = &raw const GCedWithMixin_VTABLE.0.1.slots as *const rt::Table;
        this.base_Mixin.base.vptr = &raw const GCedWithMixin_VTABLE.0.2.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder_vtable {
    pub Trace: unsafe fn(*const Holder, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub vptr: *const rt::Table,
    pub base_ref: BasicMember_GCedWithMixin_bac0,
    pub mixin_ref: BasicMember_Mixin_861e,
}

pub static Holder_VTABLE: rt::Const<(rt::VTable<Holder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Holder_vtable { Trace: Holder::Trace },
},));

impl Holder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, object: *mut GCedWithMixin) {
        (*this).vptr = &raw const Holder_VTABLE.0.0.slots as *const rt::Table;
        BasicMember_GCedWithMixin_bac0::internal_ctor_T_5f805(&raw mut (*this).base_ref, object);
        BasicMember_Mixin_861e::internal_ctor_T_5f805(
            &raw mut (*this).mixin_ref,
            if object.is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (*object).base_Mixin },
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCedWithMixin(visitor, &raw const (*this).base_ref);
        Visitor::Trace::<Mixin>(visitor, &raw const (*this).mixin_ref);
    }
}

#[inline(never)]
pub unsafe fn DispatchTrace_8fd2(visitor: *mut Visitor, ref_: *mut BasicMember_GCedWithMixin_bac0) {
    Visitor::Trace_GCedWithMixin(visitor, ref_);
}

#[inline(never)]
pub unsafe fn DispatchTrace_ecea(visitor: *mut Visitor, ref_: *mut BasicMember_Mixin_861e) {
    Visitor::Trace::<Mixin>(visitor, ref_);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trace_Static_Benchmark {
    pub base: BenchmarkWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trace_Static_Benchmark_vtable {
    pub destroy: unsafe fn(*mut Trace_Static_Benchmark),
    pub delete: unsafe fn(*mut Trace_Static_Benchmark),
    pub Run: unsafe fn(*mut Trace_Static_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut Trace_Static_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut Trace_Static_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut Trace_Static_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut Trace_Static_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut Trace_Static_Benchmark, *mut State),
}

pub static Trace_Static_Benchmark_VTABLE: rt::Const<(rt::VTable<Trace_Static_Benchmark_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Trace_Static_Benchmark_vtable {
            destroy: Trace_Static_Benchmark::dtor,
            delete: |p0| unsafe {
                Trace_Static_Benchmark::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: |p0, p1| unsafe { BenchmarkWithHeap::SetUp(p0 as *mut BenchmarkWithHeap, p1) },
            TearDown_2: |p0, p1| unsafe { BenchmarkWithHeap::TearDown(p0 as *mut BenchmarkWithHeap, p1) },
            BenchmarkCase: Trace_Static_Benchmark::BenchmarkCase,
        },
    },));

impl Trace_Static_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        rt::local!(holder, BasicPersistent<Holder, StrongPersistentPolicy>);
        BasicPersistent::<Holder, StrongPersistentPolicy>::internal_ctor_Holder_ptr_SourceLocation_c1df3(
            holder,
            MakeGarbageCollected_Holder_GCedWithMixin_ptr(
                Heap::GetAllocationHandle(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)),
                &mut MakeGarbageCollected_GCedWithMixin(Heap::GetAllocationHandle(BenchmarkWithHeap::heap(
                    this as *const BenchmarkWithHeap,
                ))),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e06e2.p() }),
        );
        let _holder = rt::guard(holder);
        let mut visitor = VisitorBase::new();
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            DispatchTrace_8fd2(
                &raw mut visitor as *mut Visitor,
                &raw mut (*BasicPersistent::<Holder, StrongPersistentPolicy>::op_arrow(holder)).base_ref,
            );
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithHeap::ctor(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = &raw const Trace_Static_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Trace/Static".as_ptr(), rt::zeroed!(allocator<i8>));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BenchmarkWithHeap::dtor(this as *mut BenchmarkWithHeap); }
}

pub static benchmark_uniq_2Trace_Static_Benchmark: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2Trace_Static_Benchmark() {
    *benchmark_uniq_2Trace_Static_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<Trace_Static_Benchmark>(
            &mut rt::scoped(make_unique_Trace_Static_Benchmark_0()).0,
        ))
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trace_Dynamic_Benchmark {
    pub base: BenchmarkWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trace_Dynamic_Benchmark_vtable {
    pub destroy: unsafe fn(*mut Trace_Dynamic_Benchmark),
    pub delete: unsafe fn(*mut Trace_Dynamic_Benchmark),
    pub Run: unsafe fn(*mut Trace_Dynamic_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut Trace_Dynamic_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut Trace_Dynamic_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut Trace_Dynamic_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut Trace_Dynamic_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut Trace_Dynamic_Benchmark, *mut State),
}

pub static Trace_Dynamic_Benchmark_VTABLE: rt::Const<(rt::VTable<Trace_Dynamic_Benchmark_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Trace_Dynamic_Benchmark_vtable {
            destroy: Trace_Dynamic_Benchmark::dtor,
            delete: |p0| unsafe {
                Trace_Dynamic_Benchmark::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: |p0, p1| unsafe { BenchmarkWithHeap::SetUp(p0 as *mut BenchmarkWithHeap, p1) },
            TearDown_2: |p0, p1| unsafe { BenchmarkWithHeap::TearDown(p0 as *mut BenchmarkWithHeap, p1) },
            BenchmarkCase: Trace_Dynamic_Benchmark::BenchmarkCase,
        },
    },));

impl Trace_Dynamic_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        rt::local!(holder, BasicPersistent<Holder, StrongPersistentPolicy>);
        BasicPersistent::<Holder, StrongPersistentPolicy>::internal_ctor_Holder_ptr_SourceLocation_c1df3(
            holder,
            MakeGarbageCollected_Holder_GCedWithMixin_ptr(
                Heap::GetAllocationHandle(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)),
                &mut MakeGarbageCollected_GCedWithMixin(Heap::GetAllocationHandle(BenchmarkWithHeap::heap(
                    this as *const BenchmarkWithHeap,
                ))),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f82eb.p() }),
        );
        let _holder = rt::guard(holder);
        let mut visitor = VisitorBase::new();
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            DispatchTrace_ecea(
                &raw mut visitor as *mut Visitor,
                &raw mut (*BasicPersistent::<Holder, StrongPersistentPolicy>::op_arrow(holder)).mixin_ref,
            );
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithHeap::ctor(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = &raw const Trace_Dynamic_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Trace/Dynamic".as_ptr(), rt::zeroed!(allocator<i8>));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BenchmarkWithHeap::dtor(this as *mut BenchmarkWithHeap); }
}

pub static benchmark_uniq_3Trace_Dynamic_Benchmark: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3Trace_Dynamic_Benchmark() {
    *benchmark_uniq_3Trace_Dynamic_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<Trace_Dynamic_Benchmark>(
            &mut rt::scoped(make_unique_Trace_Dynamic_Benchmark_0()).0,
        ))
    };
}
