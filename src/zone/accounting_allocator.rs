// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/accounting-allocator.cc, src/zone/accounting-allocator.h

use std::ptr;
use crate::include::v8_internal::{GB, KB};
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::optional::{NULLOPT, OptionalVirtualMemory};
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetZone;
use crate::src::base::logging::check;
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::platform::memory::AllocationResult;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::logging::tracing_flags::{TracingFlags, ZONE_STATS};
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::allocation::{
    VirtualMemory, alloc_at_least_with_retry, get_platform_page_allocator, on_critical_memory_pressure,
};
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_segment::Segment;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccountingAllocator {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub current_memory_usage: atomic<usize, __atomic_base<usize>>,
    pub max_memory_usage: atomic<usize, __atomic_base<usize>>,
}

impl AccountingAllocator {
    /// Smaller segments always come from malloc(). A zone grows its segments until
    /// they have this size (see {Zone::expand}), so only large zones get managed
    /// memory. It comes in pieces which are larger than what most zones ever need,
    /// and which stay resident as a whole while they are reused.
    pub const MIN_MANAGED_SEGMENT_SIZE: usize = (128 * KB) as usize;

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AccountingAllocatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn get_current_memory_usage(&self) -> usize { self.current_memory_usage.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn get_max_memory_usage(&self) -> usize { self.max_memory_usage.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn trace_zone_creation(&self, zone: Ptr<Zone>) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        self.dyn_trace_zone_creation_impl(zone);
    }

    #[inline]
    pub unsafe fn trace_zone_destruction(&self, zone: Ptr<Zone>) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        self.dyn_trace_zone_destruction_impl(zone);
    }

    #[inline]
    pub unsafe fn trace_allocate_segment(&self, segment: Ptr<Segment>) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        self.dyn_trace_allocate_segment_impl(segment);
    }

    #[inline(always)]
    pub unsafe fn dyn_trace_zone_creation_impl(&self, zone: Ptr<Zone>) {
        ((*self.p().cast::<Ptr<AccountingAllocatorVtable>>()).trace_zone_creation_impl)(self.p().raw(), zone.raw())
    }

    #[inline]
    pub unsafe fn trace_zone_creation_impl(&self, zone: Ptr<Zone>) {}

    #[inline(always)]
    pub unsafe fn dyn_trace_zone_destruction_impl(&self, zone: Ptr<Zone>) {
        ((*self.p().cast::<Ptr<AccountingAllocatorVtable>>()).trace_zone_destruction_impl)(self.p().raw(), zone.raw())
    }

    #[inline]
    pub unsafe fn trace_zone_destruction_impl(&self, zone: Ptr<Zone>) {}

    #[inline(always)]
    pub unsafe fn dyn_trace_allocate_segment_impl(&self, segment: Ptr<Segment>) {
        ((*self.p().cast::<Ptr<AccountingAllocatorVtable>>()).trace_allocate_segment_impl)(
            self.p().raw(),
            segment.raw(),
        )
    }

    #[inline]
    pub unsafe fn trace_allocate_segment_impl(&self, segment: Ptr<Segment>) {}

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccountingAllocatorVtable {
    pub destroy: unsafe fn(*mut AccountingAllocator),
    pub delete: unsafe fn(*mut AccountingAllocator),
    pub trace_zone_creation_impl: unsafe fn(*mut AccountingAllocator, *const Zone),
    pub trace_zone_destruction_impl: unsafe fn(*mut AccountingAllocator, *const Zone),
    pub trace_allocate_segment_impl: unsafe fn(*mut AccountingAllocator, *mut Segment),
}

impl rt::Destroy for AccountingAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccountingAllocator) { AccountingAllocator::destroy(&*this) }
}

pub static ACCOUNTING_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<AccountingAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AccountingAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_zone_creation_impl: |p0, p1| unsafe { (*p0).trace_zone_creation_impl(Ptr::new(p1)) },
            trace_zone_destruction_impl: |p0, p1| unsafe { (*p0).trace_zone_destruction_impl(Ptr::new(p1)) },
            trace_allocate_segment_impl: |p0, p1| unsafe { (*p0).trace_allocate_segment_impl(Ptr::new(p1)) },
        },
    },));

/// TODO(479122452): Consider merging this into `AccountingAllocator`,
/// or at least use `TracingAccountingAllocator` in more places instead.
/// As of 2026-01, we are often creating Zones from `AccountingAllocator`s,
/// which then don't appear in the tracing output of `--trace-zone-stats`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingAccountingAllocator {
    pub base: AccountingAllocator,
    pub nesting_depth: atomic<usize, __atomic_base<usize>>,
    pub mutex: Mutex,
    pub active_zones: UnorderedSetZone,
    /// This value is increased on both allocations and deallocations.
    pub memory_traffic_since_last_report: usize,
}

rt::derives!(TracingAccountingAllocator, base: AccountingAllocator);

impl TracingAccountingAllocator {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        AccountingAllocator::construct_with_isolate(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(TRACING_ACCOUNTING_ALLOCATOR_VTABLE));
        self.m().nesting_depth = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.mutex.construct();
        self.m().active_zones = UnorderedSetZone::new();
        self.m().memory_traffic_since_last_report = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TRACING_ACCOUNTING_ALLOCATOR_VTABLE));
        self.active_zones.destroy();
        self.mutex.destroy();
        AccountingAllocator::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingAccountingAllocatorVtable {
    pub destroy: unsafe fn(*mut TracingAccountingAllocator),
    pub delete: unsafe fn(*mut TracingAccountingAllocator),
    pub trace_zone_creation_impl: unsafe fn(*mut TracingAccountingAllocator, *const Zone),
    pub trace_zone_destruction_impl: unsafe fn(*mut TracingAccountingAllocator, *const Zone),
    pub trace_allocate_segment_impl: unsafe fn(*mut TracingAccountingAllocator, *mut Segment),
}

pub static TRACING_ACCOUNTING_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<TracingAccountingAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TracingAccountingAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_zone_creation_impl: |p0, p1| unsafe { (*p0).trace_zone_creation_impl(Ptr::new(p1)) },
            trace_zone_destruction_impl: |p0, p1| unsafe { (*p0).trace_zone_destruction_impl(Ptr::new(p1)) },
            trace_allocate_segment_impl: |p0, p1| unsafe { (*p0).trace_allocate_segment_impl(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedZones {
    pub _empty: u8,
}

impl ManagedZones {
    #[inline]
    pub unsafe fn is_enabled(isolate: Ptr<Isolate>) -> bool {
        V8_FLAGS.managed_zone_memory.to_value()
            && (!isolate.is_null() || V8_FLAGS.managed_zone_memory_for_isolate_independent_memory.to_value())
    }

    #[inline]
    pub unsafe fn should_manage(requested_bytes: usize) -> bool {
        requested_bytes >= AccountingAllocator::MIN_MANAGED_SEGMENT_SIZE
    }

    /// Whether memory of this size comes from {allocate_segment_with_retry}.
    #[inline]
    pub unsafe fn is_managed(segment_size: usize) -> bool { segment_size >= Self::MIN_ZONE_PAGE_SIZE }

    #[inline]
    pub unsafe fn get_or_create_memory_for_segment(
        ret: Ptr<OptionalVirtualMemory>,
        isolate: Ptr<Isolate>,
        bytes: usize,
    ) {
        rt::dcheck!(0 == bytes % Self::MIN_ZONE_PAGE_SIZE);
        // Only consult the pool if the size is exactly the zone page size. Larger
        // sizes may be required and just bypass the pool.
        if bytes == Self::MIN_ZONE_PAGE_SIZE {
            IsolateGroup::current().memory_pool().remove_zone_reservation(ret, isolate);
            let _maybe_reservation = rt::guard(ret);
            if ret.to_bool() {
                core::mem::forget(_maybe_reservation);
                return;
            }
        }
        let platform_page_allocator = get_platform_page_allocator();
        rt::object!(
            memory = VirtualMemory::construct_with_page_allocator(
                platform_page_allocator,
                bytes,
                PageAllocatorAllocationHint::new(),
                Self::MIN_ZONE_PAGE_ALIGNMENT,
                PageAllocatorPermission::ReadWrite
            )
        );
        if !memory.is_reserved() {
            *ret.m() = OptionalVirtualMemory::from_nullopt_t(NULLOPT);
            return;
        }
        check!(
            is_aligned(memory.address(), Self::MIN_ZONE_PAGE_ALIGNMENT),
            c"IsAligned(memory.address(), kMinZonePageAlignment)"
        );
        ret.construct_from_value(memory);
    }

    #[inline]
    pub unsafe fn allocate_segment(isolate: Ptr<Isolate>, mut bytes: usize) -> AllocationResult<Ptr<rt::c_void>> {
        if bytes >= MAX_SIZE {
            return AllocationResult::<Ptr<rt::c_void>> { ptr: Ptr::null(), count: bytes };
        }
        let mut memory: Ptr<rt::c_void> = Ptr::null();
        bytes = round_up_usize(bytes, Self::MIN_ZONE_PAGE_SIZE as isize);
        rt::object!(OptionalVirtualMemory, mut maybe_reservation = Self::get_or_create_memory_for_segment(isolate, bytes));
        if maybe_reservation.to_bool() {
            rt::object!(reservation = VirtualMemory::construct_move(maybe_reservation.value_mut()));
            rt::dcheck!(reservation.is_reserved());
            rt::dcheck!(reservation.size() == bytes);
            memory = Ptr::new(reservation.address() as *mut rt::c_void);
            // Don't let the reservation be freed by destructor. From now on the
            // reservation will be managed via a pair {memory, bytes}.
            reservation.reset();
        }
        AllocationResult::<Ptr<rt::c_void>> { ptr: memory, count: bytes }
    }
}

pub const MAX_SIZE: usize = 2 * GB as usize;

impl ManagedZones {
    #[inline]
    pub unsafe fn allocate_segment_with_retry(
        isolate: Ptr<Isolate>,
        bytes: usize,
    ) -> AllocationResult<Ptr<rt::c_void>> {
        let mut result = AllocationResult::<Ptr<rt::c_void>> { ptr: Ptr::null(), count: 0 };
        for _ in 0..ALLOCATION_TRIES {
            result = Self::allocate_segment(isolate, bytes);
            if !result.ptr.is_null() {
                break;
            }
            on_critical_memory_pressure();
        }
        result
    }
}

pub const ALLOCATION_TRIES: usize = 2;

impl ManagedZones {
    #[inline]
    pub unsafe fn return_segment(isolate: Ptr<Isolate>, memory: Ptr<rt::c_void>, bytes: usize) {
        rt::scoped!(
            VirtualMemory,
            reservation = VirtualMemory::new(get_platform_page_allocator(), memory.raw() as usize, bytes)
        );
        if reservation.size() == Self::MIN_ZONE_PAGE_SIZE {
            rt::temp!(t, VirtualMemory);
            IsolateGroup::current().memory_pool().add_zone_reservation(isolate, {
                t.p().construct_move(reservation.p());
                t.live()
            });
        }
        // Reservation will be automatically freed here otherwise.
    }

    pub const MIN_ZONE_PAGE_SIZE: usize = (512 * KB) as usize;

    pub const MIN_ZONE_PAGE_ALIGNMENT: usize = (16 * KB) as usize;
}

impl AccountingAllocator {
    /// TODO(409953791): Consider making this constructor private. We have several
    /// places where we create an ad-hoc `AccountingAllocator` only for creating a
    /// single, temporary Zone where we should instead use some already available
    /// allocator. Increasing the API friction might help reducing the number of
    /// allocator instances.
    pub unsafe fn construct(&self) { self.construct_with_isolate(Ptr::null()); }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().vptr = Ptr::new(rt::table!(ACCOUNTING_ALLOCATOR_VTABLE));
        self.m().isolate = isolate;
        self.m().current_memory_usage = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().max_memory_usage = atomic::<usize, __atomic_base<usize>>::from_value(0);
    }

    pub unsafe fn destroy(&self) { self.m().vptr = Ptr::new(rt::table!(ACCOUNTING_ALLOCATOR_VTABLE)); }

    /// Allocates a new segment. Returns nullptr on failed allocation.
    pub unsafe fn allocate_segment(&self, requested_bytes: usize) -> Ptr<Segment> {
        let memory: AllocationResult<Ptr<rt::c_void>> =
            if ManagedZones::is_enabled(self.isolate) && ManagedZones::should_manage(requested_bytes) {
                ManagedZones::allocate_segment_with_retry(self.isolate, requested_bytes)
            } else {
                alloc_at_least_with_retry(requested_bytes)
            };
        if memory.ptr.is_null() {
            return Ptr::null();
        }
        let current =
            self.current_memory_usage.fetch_add(memory.count, MEMORY_ORDER_RELAXED).wrapping_add(memory.count);
        let mut max = self.max_memory_usage.load(MEMORY_ORDER_RELAXED);
        while current > max && !self.max_memory_usage.compare_exchange_weak(max.p(), current, MEMORY_ORDER_RELAXED) {
            // {max} was updated by {compare_exchange_weak}; retry.
        }
        rt::dcheck!(size_of::<Segment>() <= memory.count);
        rt::new_at(memory.ptr.cast::<Segment>(), Segment::new(memory.count))
    }

    /// Return unneeded segments to either insert them into the pool or release
    /// them if the pool is already full or memory pressure is high.
    pub unsafe fn return_segment(&self, segment: Ptr<Segment>) {
        segment.zap_contents();
        let segment_size = segment.total_size();
        self.current_memory_usage.fetch_sub(segment_size, MEMORY_ORDER_RELAXED);
        segment.zap_header();
        if ManagedZones::is_enabled(self.isolate) && ManagedZones::is_managed(segment_size) {
            ManagedZones::return_segment(self.isolate, segment.cast(), segment_size);
        } else {
            rt::free(segment.cast::<rt::c_void>());
        }
    }
}

impl TracingAccountingAllocator {
    pub unsafe fn trace_zone_creation_impl(&self, zone: Ptr<Zone>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.active_zones.insert_copy(zone.p());
        self.nesting_depth.post_inc(0);
    }

    pub unsafe fn trace_zone_destruction_impl(&self, zone: Ptr<Zone>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.update_memory_traffic_and_report_memory_usage(zone.segment_bytes_allocated());
        self.active_zones.erase_value(zone.p());
        self.nesting_depth.post_dec(0);
    }

    pub unsafe fn trace_allocate_segment_impl(&self, segment: Ptr<Segment>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.update_memory_traffic_and_report_memory_usage(segment.total_size());
    }

    pub unsafe fn update_memory_traffic_and_report_memory_usage(&self, memory_traffic_delta: usize) {
        if !V8_FLAGS.trace_zone_stats.to_value()
            && (ZONE_STATS.p().load(MEMORY_ORDER_RELAXED) & TracingCategoryObserver::ENABLED_BY_TRACING) == 0
        {
            // Don't print anything if the zone tracing was enabled only because of
            // v8_flags.trace_zone_type_stats.
            return;
        }
        self.m().memory_traffic_since_last_report =
            self.memory_traffic_since_last_report.wrapping_add(memory_traffic_delta);
        if self.memory_traffic_since_last_report < V8_FLAGS.zone_stats_tolerance.to_value() {
            return;
        }
        self.m().memory_traffic_since_last_report = 0;
        rt::object!(string, trace_str = self.dump(true));
        if V8_FLAGS.trace_zone_stats.to_value() {
            printf(c"{\"type\": \"v8-zone-trace\", \"stats\": %s}\n".p(), rt::va!(trace_str.c_str()));
        }
        if (ZONE_STATS.p().load(MEMORY_ORDER_RELAXED) & TracingCategoryObserver::ENABLED_BY_TRACING) != 0 {}
    }

    pub unsafe fn dump(&self, ret: Ptr<string>, dump_details: bool) {
        rt::object!(out = ostringstream::construct());
        // Note: Neither isolate nor zones are locked, so be careful with accesses
        // as the allocator is potentially used on a concurrent thread.
        if !self.isolate().is_null() {
            let time = self.isolate().time_millis_since_init();
            print_str(
                print_str(
                    print_str(
                        print_str(print_str(out.cast(), c"{".p()), c"\"isolate\": \"".p())
                            .shl_void(self.isolate().cast()),
                        c"\", ".p(),
                    ),
                    c"\"time\": ".p(),
                )
                .shl_f64(time),
                c", ".p(),
            );
        } else {
            print_str(print_str(out.cast(), c"{".p()), c"\"isolate\": null, ".p());
        }
        let mut total_segment_bytes_allocated: usize = 0;
        let mut total_zone_allocation_size: usize = 0;
        let mut total_zone_freed_size: usize = 0;
        if dump_details {
            // Print detailed zone stats if memory usage changes direction.
            print_str(out.cast(), c"\"zones\": [".p());
            let mut first = true;
            let begin = self.active_zones.begin_mut();
            let end = self.active_zones.end_mut();
            while ne_hash_const_iterator(begin, end) {
                let zone = *begin.deref();
                let zone_segment_bytes_allocated = zone.segment_bytes_allocated();
                let zone_allocation_size = zone.allocation_size_for_tracing();
                let freed_size = zone.freed_size_for_tracing();
                if first {
                    first = false;
                } else {
                    print_str(out.cast(), c", ".p());
                }
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(print_str(out.cast(), c"{".p()), c"\"name\": \"".p()),
                                                zone.name(),
                                            ),
                                            c"\", ".p(),
                                        ),
                                        c"\"allocated\": ".p(),
                                    )
                                    .shl_usize(zone_segment_bytes_allocated),
                                    c", ".p(),
                                ),
                                c"\"used\": ".p(),
                            )
                            .shl_usize(zone_allocation_size),
                            c", ".p(),
                        ),
                        c"\"freed\": ".p(),
                    )
                    .shl_usize(freed_size),
                    c"}".p(),
                );
                total_segment_bytes_allocated =
                    total_segment_bytes_allocated.wrapping_add(zone_segment_bytes_allocated);
                total_zone_allocation_size = total_zone_allocation_size.wrapping_add(zone_allocation_size);
                total_zone_freed_size = total_zone_freed_size.wrapping_add(freed_size);
                begin.inc();
            }
            print_str(out.cast(), c"], ".p());
        } else {
            // Just calculate total allocated/used memory values.
            let begin = self.active_zones.begin_mut();
            let end = self.active_zones.end_mut();
            while ne_hash_const_iterator(begin, end) {
                let zone = *begin.deref();
                total_segment_bytes_allocated =
                    total_segment_bytes_allocated.wrapping_add(zone.segment_bytes_allocated());
                total_zone_allocation_size =
                    total_zone_allocation_size.wrapping_add(zone.allocation_size_for_tracing());
                total_zone_freed_size = total_zone_freed_size.wrapping_add(zone.freed_size_for_tracing());
                begin.inc();
            }
        }
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(out.cast(), c"\"allocated\": ".p()).shl_usize(total_segment_bytes_allocated),
                            c", ".p(),
                        ),
                        c"\"used\": ".p(),
                    )
                    .shl_usize(total_zone_allocation_size),
                    c", ".p(),
                ),
                c"\"freed\": ".p(),
            )
            .shl_usize(total_zone_freed_size),
            c"}".p(),
        );
        out.str_move(ret);
    }
}
