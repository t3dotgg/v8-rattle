// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/trace_perf.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected, make_garbage_collected_4};
use crate::include::cppgc::garbage_collected::{GarbageCollected, GarbageCollectedMixin};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::StrongMemberTag;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::memory::{
    make_unique_trace_dynamic_benchmark, make_unique_trace_static_benchmark,
};
use crate::test_::benchmarks::cpp::cppgc::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_2_VALUE, SOURCE_LOCATION_IMPL_VALUE,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: Ptr<rt::Table>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_VTABLE)) } }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayload {
    pub vptr: Ptr<rt::Table>,
}

impl OtherPayload {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(OTHER_PAYLOAD_VTABLE)) } }

    #[inline]
    pub unsafe fn dummy_getter(&self) -> Ptr<rt::c_void> { Ptr::null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherPayloadVtable {
    pub dummy_getter: unsafe fn(*mut OtherPayload) -> *mut rt::c_void,
}

pub static OTHER_PAYLOAD_VTABLE: rt::Const<(rt::VTable<OtherPayloadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OtherPayloadVtable { dummy_getter: |p0| unsafe { (*p0).dummy_getter().raw() } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(Mixin, base: GarbageCollectedMixin);

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(MIXIN_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_g_ced: GCed,
    pub base_other_payload: OtherPayload,
    pub base_mixin: Mixin,
}

rt::derives!(GCedWithMixin, base_g_ced: GCed);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base_g_ced: GCed::new(), base_other_payload: OtherPayload::new(), base_mixin: Mixin::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE));
        this.base_other_payload.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE, 1));
        this.base_mixin.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE, 2));
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}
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
        type_info: ptr::null(),
        slots: GCedWithMixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedWithMixin, base_other_payload) as isize),
        type_info: ptr::null(),
        slots: OtherPayloadVtable { dummy_getter: |p0| unsafe { (*p0).dummy_getter().raw() } },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GCedWithMixin, base_mixin) as isize),
        type_info: ptr::null(),
        slots: MixinVtable {
            trace: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GCedWithMixin, base_mixin))
                    .cast::<GCedWithMixin>()
                    .trace(Ptr::new(p1))
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub vptr: Ptr<rt::Table>,
    pub base_ref: BasicMember<GCedWithMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub mixin_ref: BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Holder {
    #[inline]
    pub unsafe fn construct(&self, object: Ptr<GCedWithMixin>) {
        self.m().vptr = Ptr::new(rt::table!(HOLDER_VTABLE));
        self.base_ref.construct(object);
        self.mixin_ref.construct(if object.is_null() { Ptr::null() } else { object.base_mixin.p() });
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace(self.base_ref.p());
        visitor.trace_2(self.mixin_ref.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HolderVtable {
    pub trace: unsafe fn(*const Holder, *mut Visitor),
}

pub static HOLDER_VTABLE: rt::Const<(rt::VTable<HolderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HolderVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(Holder as GarbageCollected<Holder>);

rt::forward!(Holder as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[inline(never)]
pub unsafe fn dispatch_trace_g_ced_with_mixin(
    visitor: Ptr<Visitor>,
    ref_: Ptr<BasicMember<GCedWithMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
) {
    visitor.trace(ref_);
}

#[inline(never)]
pub unsafe fn dispatch_trace_mixin(
    visitor: Ptr<Visitor>,
    ref_: Ptr<BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
) {
    visitor.trace_2(ref_);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStaticBenchmark {
    pub base: BenchmarkWithHeap,
}

rt::derives!(TraceStaticBenchmark, base: BenchmarkWithHeap);

impl TraceStaticBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        rt::object!(
            holder = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_holder(
                make_garbage_collected_4::<Holder, _, _>(
                    self.heap().get_allocation_handle(),
                    Ptr::to(&mut make_garbage_collected::<GCedWithMixin>(self.heap().get_allocation_handle()))
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() })
            )
        );
        let mut visitor = VisitorBase::new();
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            dispatch_trace_g_ced_with_mixin(visitor.p().cast(), holder.base_ref.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TraceStaticBenchmarkVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BenchmarkWithHeap::destroy(self); }
}

pub static BENCHMARK_UNIQ_2_TRACE_STATIC_BENCHMARK: rt::Late<Ptr<Benchmark>> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_trace_static_benchmark() {
    *BENCHMARK_UNIQ_2_TRACE_STATIC_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_trace_static_benchmark()).0,
        )))
    };
}

impl TraceStaticBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACE_STATIC_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(&mut rt::scoped(string::with_value(c"Trace/Static".p(), rt::zeroed!(allocator<i8>))).0));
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
        type_info: ptr::null(),
        slots: TraceStaticBenchmarkVtable {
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
pub struct TraceDynamicBenchmark {
    pub base: BenchmarkWithHeap,
}

rt::derives!(TraceDynamicBenchmark, base: BenchmarkWithHeap);

impl TraceDynamicBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        rt::object!(
            holder = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_holder(
                make_garbage_collected_4::<Holder, _, _>(
                    self.heap().get_allocation_handle(),
                    Ptr::to(&mut make_garbage_collected::<GCedWithMixin>(self.heap().get_allocation_handle()))
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() })
            )
        );
        let mut visitor = VisitorBase::new();
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            dispatch_trace_mixin(visitor.p().cast(), holder.mixin_ref.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TraceDynamicBenchmarkVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BenchmarkWithHeap::destroy(self); }
}

pub static BENCHMARK_UNIQ_3_TRACE_DYNAMIC_BENCHMARK: rt::Late<Ptr<Benchmark>> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_trace_dynamic_benchmark() {
    *BENCHMARK_UNIQ_3_TRACE_DYNAMIC_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_trace_dynamic_benchmark()).0,
        )))
    };
}

impl TraceDynamicBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACE_DYNAMIC_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(&mut rt::scoped(string::with_value(c"Trace/Dynamic".p(), rt::zeroed!(allocator<i8>))).0));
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
        type_info: ptr::null(),
        slots: TraceDynamicBenchmarkVtable {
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
