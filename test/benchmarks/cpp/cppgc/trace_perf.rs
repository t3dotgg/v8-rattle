// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/trace_perf.cc

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, ConstructWithObject, New, make_garbage_collected, make_garbage_collected_2,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::StrongMemberTag;
use crate::src::base::lazy_instance::Construct;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_2_VALUE, SOURCE_LOCATION_IMPL_VALUE,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, StateIterator};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: *const rt::Table,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(G_CED_VTABLE) } }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable { trace: GCed::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload {
    pub vptr: *const rt::Table,
}

impl OtherPayload {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(OTHER_PAYLOAD_VTABLE) } }

    #[inline]
    pub unsafe fn dummy_getter(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayloadVtable {
    pub dummy_getter: unsafe fn(*mut OtherPayload) -> *mut rt::c_void,
}

pub static OTHER_PAYLOAD_VTABLE: rt::Const<(rt::VTable<OtherPayloadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherPayloadVtable { dummy_getter: OtherPayload::dummy_getter },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = rt::table!(MIXIN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MixinVtable { trace: Mixin::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_g_ced: GCed,
    pub base_other_payload: OtherPayload,
    pub base_mixin: Mixin,
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base_g_ced: GCed::new(), base_other_payload: OtherPayload::new(), base_mixin: Mixin::new() };
        this.base_g_ced.vptr = rt::table!(G_CED_WITH_MIXIN_VTABLE);
        this.base_other_payload.vptr = rt::table!(G_CED_WITH_MIXIN_VTABLE, 1);
        this.base_mixin.base.vptr = rt::table!(G_CED_WITH_MIXIN_VTABLE, 2);
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(
    rt::VTable<GCedWithMixinVtable>,
    rt::VTable<OtherPayloadVtable>,
    rt::VTable<MixinVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedWithMixinVtable { trace: GCedWithMixin::trace },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedWithMixin, base_other_payload) as isize),
        type_info: std::ptr::null(),
        slots: OtherPayloadVtable { dummy_getter: |p0| unsafe { OtherPayload::dummy_getter(p0) } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedWithMixin, base_mixin) as isize),
        type_info: std::ptr::null(),
        slots: MixinVtable {
            trace: |p0, p1| unsafe {
                GCedWithMixin::trace(
                    (p0 as *const u8).sub(offset_of!(GCedWithMixin, base_mixin)) as *const GCedWithMixin,
                    p1,
                )
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub vptr: *const rt::Table,
    pub base_ref: BasicMember<GCedWithMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub mixin_ref: BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Holder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, object: *mut GCedWithMixin) {
        (*this).vptr = rt::table!(HOLDER_VTABLE);
        <BasicMember<GCedWithMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).base_ref,
            object,
        );
        <BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).mixin_ref,
            if object.is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (*object).base_mixin },
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCedWithMixin>(visitor, &raw const (*this).base_ref);
        Visitor::trace_2::<Mixin>(visitor, &raw const (*this).mixin_ref);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HolderVtable {
    pub trace: unsafe fn(*const Holder, *mut Visitor),
}

pub static HOLDER_VTABLE: rt::Const<(rt::VTable<HolderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HolderVtable { trace: Holder::trace },
},));

rt::forward!(Holder as ConstructWithObject<*mut GCedWithMixin>: construct(this: *mut Self, object: *mut GCedWithMixin) = Self::construct);

#[inline(never)]
pub unsafe fn dispatch_trace_g_ced_with_mixin(
    visitor: *mut Visitor,
    ref_: *mut BasicMember<GCedWithMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
) {
    Visitor::trace::<GCedWithMixin>(visitor, ref_);
}

#[inline(never)]
pub unsafe fn dispatch_trace_mixin(
    visitor: *mut Visitor,
    ref_: *mut BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
) {
    Visitor::trace_2::<Mixin>(visitor, ref_);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStaticBenchmark {
    pub base: BenchmarkWithHeap,
}

impl TraceStaticBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        rt::object!(
            holder = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_holder(
                make_garbage_collected_2::<*mut GCedWithMixin, Holder, { CanContainMixins::No as i32 }>(
                    Heap::get_allocation_handle(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)),
                    &mut make_garbage_collected::<
                        GCedWithMixin,
                        AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
                        0,
                    >(Heap::get_allocation_handle(BenchmarkWithHeap::heap(
                        this as *const BenchmarkWithHeap
                    )))
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() })
            )
        );
        let mut visitor = VisitorBase::new();
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            dispatch_trace_g_ced_with_mixin(
                &raw mut visitor as *mut Visitor,
                &raw mut (*BasicPersistent::<Holder, StrongPersistentPolicy>::arrow(holder)).base_ref,
            );
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TraceStaticBenchmarkVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BenchmarkWithHeap::destroy(this as *mut BenchmarkWithHeap); }
}

pub static BENCHMARK_UNIQ_2_TRACE_STATIC_BENCHMARK: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_trace_static_benchmark() {
    *BENCHMARK_UNIQ_2_TRACE_STATIC_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<TraceStaticBenchmark, default_delete<TraceStaticBenchmark>>,
            TraceStaticBenchmark,
        >(&mut rt::scoped(make_unique_2::<TraceStaticBenchmark>()).0))
    };
}

rt::forward!(TraceStaticBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(TraceStaticBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TraceStaticBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithHeap::construct(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(TRACE_STATIC_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"Trace/Static".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStaticBenchmarkVtable {
    pub destroy: unsafe fn(*mut TraceStaticBenchmark),
    pub delete: unsafe fn(*mut TraceStaticBenchmark),
    pub run: unsafe fn(*mut TraceStaticBenchmark, *mut State),
    pub set_up: unsafe fn(*mut TraceStaticBenchmark, *const State),
    pub tear_down: unsafe fn(*mut TraceStaticBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut TraceStaticBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut TraceStaticBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut TraceStaticBenchmark, *mut State),
}

pub static TRACE_STATIC_BENCHMARK_VTABLE: rt::Const<(rt::VTable<TraceStaticBenchmarkVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceStaticBenchmarkVtable {
            destroy: TraceStaticBenchmark::destroy,
            delete: |p0| unsafe {
                TraceStaticBenchmark::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: |p0, p1| unsafe { BenchmarkWithHeap::set_up(p0 as *mut BenchmarkWithHeap, p1) },
            tear_down_2: |p0, p1| unsafe { BenchmarkWithHeap::tear_down(p0 as *mut BenchmarkWithHeap, p1) },
            benchmark_case: TraceStaticBenchmark::benchmark_case,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDynamicBenchmark {
    pub base: BenchmarkWithHeap,
}

impl TraceDynamicBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        rt::object!(
            holder = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_holder(
                make_garbage_collected_2::<*mut GCedWithMixin, Holder, { CanContainMixins::No as i32 }>(
                    Heap::get_allocation_handle(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap)),
                    &mut make_garbage_collected::<
                        GCedWithMixin,
                        AllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
                        0,
                    >(Heap::get_allocation_handle(BenchmarkWithHeap::heap(
                        this as *const BenchmarkWithHeap
                    )))
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() })
            )
        );
        let mut visitor = VisitorBase::new();
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            dispatch_trace_mixin(
                &raw mut visitor as *mut Visitor,
                &raw mut (*BasicPersistent::<Holder, StrongPersistentPolicy>::arrow(holder)).mixin_ref,
            );
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TraceDynamicBenchmarkVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BenchmarkWithHeap::destroy(this as *mut BenchmarkWithHeap); }
}

pub static BENCHMARK_UNIQ_3_TRACE_DYNAMIC_BENCHMARK: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_trace_dynamic_benchmark() {
    *BENCHMARK_UNIQ_3_TRACE_DYNAMIC_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<TraceDynamicBenchmark, default_delete<TraceDynamicBenchmark>>,
            TraceDynamicBenchmark,
        >(&mut rt::scoped(make_unique_2::<TraceDynamicBenchmark>()).0))
    };
}

rt::forward!(TraceDynamicBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(TraceDynamicBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TraceDynamicBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithHeap::construct(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(TRACE_DYNAMIC_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"Trace/Dynamic".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDynamicBenchmarkVtable {
    pub destroy: unsafe fn(*mut TraceDynamicBenchmark),
    pub delete: unsafe fn(*mut TraceDynamicBenchmark),
    pub run: unsafe fn(*mut TraceDynamicBenchmark, *mut State),
    pub set_up: unsafe fn(*mut TraceDynamicBenchmark, *const State),
    pub tear_down: unsafe fn(*mut TraceDynamicBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut TraceDynamicBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut TraceDynamicBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut TraceDynamicBenchmark, *mut State),
}

pub static TRACE_DYNAMIC_BENCHMARK_VTABLE: rt::Const<(rt::VTable<TraceDynamicBenchmarkVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceDynamicBenchmarkVtable {
            destroy: TraceDynamicBenchmark::destroy,
            delete: |p0| unsafe {
                TraceDynamicBenchmark::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: |p0, p1| unsafe { BenchmarkWithHeap::set_up(p0 as *mut BenchmarkWithHeap, p1) },
            tear_down_2: |p0, p1| unsafe { BenchmarkWithHeap::tear_down(p0 as *mut BenchmarkWithHeap, p1) },
            benchmark_case: TraceDynamicBenchmark::benchmark_case,
        },
    },));
