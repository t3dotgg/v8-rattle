// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/accounting-allocator.cc, src/zone/accounting-allocator.h

use crate::include::v8_internal::{GB, KB};
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::memory::Delete;
use crate::lib::optional::{NULLOPT, OptionalVirtualMemory};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetZone;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::check;
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::platform::memory::AllocationResult;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::memory_pool::MemoryPool;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::logging::tracing_flags::{TracingFlags, ZONE_STATS};
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::allocation::{
    VirtualMemory, alloc_at_least_with_retry, get_platform_page_allocator, on_critical_memory_pressure,
};
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_segment::Segment;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccountingAllocator {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub current_memory_usage: atomic<usize, AtomicBaseTrue<usize>>,
    pub max_memory_usage: atomic<usize, AtomicBaseTrue<usize>>,
}

impl AccountingAllocator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AccountingAllocatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn get_current_memory_usage(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).current_memory_usage.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn get_max_memory_usage(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_memory_usage.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn trace_zone_creation(this: *mut Self, zone: *const Zone) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        Self::dyn_trace_zone_creation_impl(this, zone);
    }

    #[inline]
    pub unsafe fn trace_zone_destruction(this: *mut Self, zone: *const Zone) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        Self::dyn_trace_zone_destruction_impl(this, zone);
    }

    #[inline]
    pub unsafe fn trace_allocate_segment(this: *mut Self, segment: *mut Segment) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        Self::dyn_trace_allocate_segment_impl(this, segment);
    }

    #[inline(always)]
    pub unsafe fn dyn_trace_zone_creation_impl(this: *mut Self, zone: *const Zone) {
        ((**(this as *const *const AccountingAllocatorVtable)).trace_zone_creation_impl)(this, zone)
    }

    #[inline]
    pub unsafe fn trace_zone_creation_impl(this: *mut Self, zone: *const Zone) {}

    #[inline(always)]
    pub unsafe fn dyn_trace_zone_destruction_impl(this: *mut Self, zone: *const Zone) {
        ((**(this as *const *const AccountingAllocatorVtable)).trace_zone_destruction_impl)(this, zone)
    }

    #[inline]
    pub unsafe fn trace_zone_destruction_impl(this: *mut Self, zone: *const Zone) {}

    #[inline(always)]
    pub unsafe fn dyn_trace_allocate_segment_impl(this: *mut Self, segment: *mut Segment) {
        ((**(this as *const *const AccountingAllocatorVtable)).trace_allocate_segment_impl)(this, segment)
    }

    #[inline]
    pub unsafe fn trace_allocate_segment_impl(this: *mut Self, segment: *mut Segment) {}

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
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
    unsafe fn destroy(this: *mut AccountingAllocator) { AccountingAllocator::destroy(this) }
}

pub static ACCOUNTING_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<AccountingAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccountingAllocatorVtable {
            destroy: AccountingAllocator::destroy,
            delete: |p0| unsafe {
                AccountingAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            trace_zone_creation_impl: AccountingAllocator::trace_zone_creation_impl,
            trace_zone_destruction_impl: AccountingAllocator::trace_zone_destruction_impl,
            trace_allocate_segment_impl: AccountingAllocator::trace_allocate_segment_impl,
        },
    },));

rt::forward!(AccountingAllocator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// TODO(479122452): Consider merging this into `AccountingAllocator`,
/// or at least use `TracingAccountingAllocator` in more places instead.
/// As of 2026-01, we are often creating Zones from `AccountingAllocator`s,
/// which then don't appear in the tracing output of `--trace-zone-stats`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingAccountingAllocator {
    pub base: AccountingAllocator,
    pub nesting_depth: atomic<usize, AtomicBaseTrue<usize>>,
    pub mutex: Mutex,
    pub active_zones: UnorderedSetZone,
    /// This value is increased on both allocations and deallocations.
    pub memory_traffic_since_last_report: usize,
}

impl TracingAccountingAllocator {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        AccountingAllocator::construct_with_isolate(this as *mut AccountingAllocator, isolate);
        (*this).base.vptr = rt::table!(TRACING_ACCOUNTING_ALLOCATOR_VTABLE);
        (*this).nesting_depth = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).active_zones = UnorderedSetZone::new();
        (*this).memory_traffic_since_last_report = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TRACING_ACCOUNTING_ALLOCATOR_VTABLE);
        UnorderedSetZone::destroy(&raw mut (*this).active_zones);
        Mutex::destroy(&raw mut (*this).mutex);
        AccountingAllocator::destroy(this as *mut AccountingAllocator);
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
        type_info: std::ptr::null(),
        slots: TracingAccountingAllocatorVtable {
            destroy: TracingAccountingAllocator::destroy,
            delete: |p0| unsafe {
                TracingAccountingAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            trace_zone_creation_impl: TracingAccountingAllocator::trace_zone_creation_impl,
            trace_zone_destruction_impl: TracingAccountingAllocator::trace_zone_destruction_impl,
            trace_allocate_segment_impl: TracingAccountingAllocator::trace_allocate_segment_impl,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedZones {
    pub _empty: u8,
}

impl ManagedZones {
    #[inline]
    pub unsafe fn get_or_create_memory_for_segment(
        ret: *mut OptionalVirtualMemory,
        isolate: *mut Isolate,
        bytes: usize,
    ) {
        // Only consult the pool if the size is exactly the zone page size. Larger
        // sizes may be required and just bypass the pool.
        if bytes == Self::MIN_ZONE_PAGE_SIZE {
            MemoryPool::remove_zone_reservation(ret, IsolateGroup::memory_pool(IsolateGroup::current()), isolate);
            let _maybe_reservation = rt::guard(ret);
            if OptionalVirtualMemory::to_bool(ret) {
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
        if !VirtualMemory::is_reserved(memory) {
            *ret = OptionalVirtualMemory::from_nullopt_t(NULLOPT);
            return;
        }
        check!(
            is_aligned(VirtualMemory::address(memory), Self::MIN_ZONE_PAGE_ALIGNMENT),
            c"IsAligned(memory.address(), kMinZonePageAlignment)"
        );
        OptionalVirtualMemory::construct_from_v(ret, memory);
    }

    #[inline]
    pub unsafe fn allocate_segment(isolate: *mut Isolate, mut bytes: usize) -> AllocationResult<*mut rt::c_void> {
        if bytes >= MAX_SIZE {
            return AllocationResult::<*mut rt::c_void> { ptr: std::ptr::null_mut::<rt::c_void>(), count: bytes };
        }
        let mut memory: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        bytes = round_up_usize(bytes, Self::MIN_ZONE_PAGE_SIZE as isize);
        let mut maybe_reservation = rt::room!(OptionalVirtualMemory);
        Self::get_or_create_memory_for_segment(&raw mut maybe_reservation, isolate, bytes);
        let _maybe_reservation = rt::guard(&raw mut maybe_reservation);
        if OptionalVirtualMemory::to_bool(&raw const maybe_reservation) {
            rt::object!(
                reservation =
                    VirtualMemory::construct_move(OptionalVirtualMemory::value_mut(&raw mut maybe_reservation))
            );
            memory = VirtualMemory::address(reservation) as *mut rt::c_void;
            // Don't let the reservation be freed by destructor. From now on the
            // reservation will be managed via a pair {memory, bytes}.
            VirtualMemory::reset(reservation);
        }
        AllocationResult::<*mut rt::c_void> { ptr: memory, count: bytes }
    }
}

pub const MAX_SIZE: usize = 2 * GB as usize;

impl ManagedZones {
    #[inline]
    pub unsafe fn allocate_segment_with_retry(
        isolate: *mut Isolate,
        bytes: usize,
    ) -> AllocationResult<*mut rt::c_void> {
        let mut result = AllocationResult::<*mut rt::c_void> { ptr: std::ptr::null_mut::<rt::c_void>(), count: 0 };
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
    pub unsafe fn return_segment(isolate: *mut Isolate, memory: *mut rt::c_void, bytes: usize) {
        rt::scoped!(
            VirtualMemory,
            reservation = VirtualMemory::new(get_platform_page_allocator(), memory as usize, bytes)
        );
        if VirtualMemory::size(&raw const reservation) == Self::MIN_ZONE_PAGE_SIZE {
            {
                rt::temp!(t, VirtualMemory);
                MemoryPool::add_zone_reservation(IsolateGroup::memory_pool(IsolateGroup::current()), isolate, {
                    VirtualMemory::construct_move(t.p(), &raw mut reservation);
                    t.live()
                });
            }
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
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_isolate(this, std::ptr::null_mut::<Isolate>()); }
}

rt::forward!(AccountingAllocator as Construct: construct(this: *mut Self) = Self::construct);

impl AccountingAllocator {
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = rt::table!(ACCOUNTING_ALLOCATOR_VTABLE);
        (*this).isolate = isolate;
        (*this).current_memory_usage = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).max_memory_usage = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
    }

    pub unsafe fn destroy(this: *mut Self) { (*this).vptr = rt::table!(ACCOUNTING_ALLOCATOR_VTABLE); }

    /// Allocates a new segment. Returns nullptr on failed allocation.
    pub unsafe fn allocate_segment(this: *mut Self, requested_bytes: usize) -> *mut Segment {
        let use_managed_memory_for_isolate =
            !(*this).isolate.is_null() || V8_FLAGS.managed_zone_memory_for_isolate_independent_memory.to_bool();
        let memory: AllocationResult<*mut rt::c_void> =
            if V8_FLAGS.managed_zone_memory.to_bool() && use_managed_memory_for_isolate {
                ManagedZones::allocate_segment_with_retry((*this).isolate, requested_bytes)
            } else {
                alloc_at_least_with_retry(requested_bytes)
            };
        if memory.ptr.is_null() {
            return std::ptr::null_mut::<Segment>();
        }
        let current = AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).current_memory_usage.base,
            memory.count,
            MEMORY_ORDER_RELAXED,
        )
        .wrapping_add(memory.count);
        let mut max = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).max_memory_usage.base.base,
            MEMORY_ORDER_RELAXED,
        );
        while current > max
            && !__atomic_base::<usize, __cxx_atomic_base_impl<usize>>::compare_exchange_weak(
                &raw mut (*this).max_memory_usage.base.base,
                &raw mut max,
                current,
                MEMORY_ORDER_RELAXED,
            )
        {
            // {max} was updated by {compare_exchange_weak}; retry.
        }
        rt::new_at(memory.ptr as *mut Segment, Segment::new(memory.count))
    }

    /// Return unneeded segments to either insert them into the pool or release
    /// them if the pool is already full or memory pressure is high.
    pub unsafe fn return_segment(this: *mut Self, segment: *mut Segment) {
        Segment::zap_contents(segment);
        let segment_size = Segment::total_size(segment);
        AtomicBaseTrue::<usize>::fetch_sub(
            &raw mut (*this).current_memory_usage.base,
            segment_size,
            MEMORY_ORDER_RELAXED,
        );
        Segment::zap_header(segment);
        let use_managed_memory_for_isolate =
            !(*this).isolate.is_null() || V8_FLAGS.managed_zone_memory_for_isolate_independent_memory.to_bool();
        if V8_FLAGS.managed_zone_memory.to_bool() && use_managed_memory_for_isolate {
            ManagedZones::return_segment((*this).isolate, segment as *mut rt::c_void, segment_size);
        } else {
            rt::free(segment as *mut rt::c_void);
        }
    }
}

impl TracingAccountingAllocator {
    pub unsafe fn trace_zone_creation_impl(this: *mut Self, zone: *const Zone) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        UnorderedSetZone::insert_copy(&raw mut (*this).active_zones, &raw const zone);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).nesting_depth.base, 0);
    }

    pub unsafe fn trace_zone_destruction_impl(this: *mut Self, zone: *const Zone) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        Self::update_memory_traffic_and_report_memory_usage(this, Zone::segment_bytes_allocated(zone));
        UnorderedSetZone::erase_k(&raw mut (*this).active_zones, &raw const zone);
        AtomicBaseTrue::<usize>::post_dec(&raw mut (*this).nesting_depth.base, 0);
    }

    pub unsafe fn trace_allocate_segment_impl(this: *mut Self, segment: *mut Segment) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        Self::update_memory_traffic_and_report_memory_usage(this, Segment::total_size(segment));
    }

    pub unsafe fn update_memory_traffic_and_report_memory_usage(this: *mut Self, memory_traffic_delta: usize) {
        if !V8_FLAGS.trace_zone_stats.to_bool()
            && (__atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
                &raw const (*ZONE_STATS.p()).base.base,
                MEMORY_ORDER_RELAXED,
            ) & TracingCategoryObserver::ENABLED_BY_TRACING)
                == 0
        {
            // Don't print anything if the zone tracing was enabled only because of
            // v8_flags.trace_zone_type_stats.
            return;
        }
        (*this).memory_traffic_since_last_report =
            (*this).memory_traffic_since_last_report.wrapping_add(memory_traffic_delta);
        if (*this).memory_traffic_since_last_report < V8_FLAGS.zone_stats_tolerance.to_usize() {
            return;
        }
        (*this).memory_traffic_since_last_report = 0;
        rt::object!(string, trace_str = Self::dump(this, true));
        if V8_FLAGS.trace_zone_stats.to_bool() {
            print_f(c"{\"type\": \"v8-zone-trace\", \"stats\": %s}\n".as_ptr(), rt::va!(string::c_str(trace_str)));
        }
        if (__atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*ZONE_STATS.p()).base.base,
            MEMORY_ORDER_RELAXED,
        ) & TracingCategoryObserver::ENABLED_BY_TRACING)
            != 0
        {}
    }

    pub unsafe fn dump(ret: *mut string, this: *mut Self, dump_details: bool) {
        rt::object!(out = ostringstream::construct());
        // Note: Neither isolate nor zones are locked, so be careful with accesses
        // as the allocator is potentially used on a concurrent thread.
        if !AccountingAllocator::isolate(this as *const AccountingAllocator).is_null() {
            let time =
                Isolate::time_millis_since_init(AccountingAllocator::isolate(this as *const AccountingAllocator));
            print_str(
                ostream::shl_f64(
                    print_str(
                        print_str(
                            ostream::shl_void(
                                print_str(print_str(out as *mut ostream, c"{".as_ptr()), c"\"isolate\": \"".as_ptr()),
                                AccountingAllocator::isolate(this as *const AccountingAllocator) as *const rt::c_void,
                            ),
                            c"\", ".as_ptr(),
                        ),
                        c"\"time\": ".as_ptr(),
                    ),
                    time,
                ),
                c", ".as_ptr(),
            );
        } else {
            print_str(print_str(out as *mut ostream, c"{".as_ptr()), c"\"isolate\": null, ".as_ptr());
        }
        let mut total_segment_bytes_allocated: usize = 0;
        let mut total_zone_allocation_size: usize = 0;
        let mut total_zone_freed_size: usize = 0;
        if dump_details {
            // Print detailed zone stats if memory usage changes direction.
            print_str(out as *mut ostream, c"\"zones\": [".as_ptr());
            let mut first = true;
            let mut begin = UnorderedSetZone::begin_mut(&raw mut (*this).active_zones);
            let end = UnorderedSetZone::end_mut(&raw mut (*this).active_zones);
            while ne_hash_const_iterator::<*const Zone, *const Zone>(begin, end) {
                let zone = *begin.deref();
                let zone_segment_bytes_allocated = Zone::segment_bytes_allocated(zone);
                let zone_allocation_size = Zone::allocation_size_for_tracing(zone);
                let freed_size = Zone::freed_size_for_tracing(zone);
                if first {
                    first = false;
                } else {
                    print_str(out as *mut ostream, c", ".as_ptr());
                }
                print_str(
                    ostream::shl_usize(
                        print_str(
                            print_str(
                                ostream::shl_usize(
                                    print_str(
                                        print_str(
                                            ostream::shl_usize(
                                                print_str(
                                                    print_str(
                                                        print_str(
                                                            print_str(
                                                                print_str(out as *mut ostream, c"{".as_ptr()),
                                                                c"\"name\": \"".as_ptr(),
                                                            ),
                                                            Zone::name(zone),
                                                        ),
                                                        c"\", ".as_ptr(),
                                                    ),
                                                    c"\"allocated\": ".as_ptr(),
                                                ),
                                                zone_segment_bytes_allocated,
                                            ),
                                            c", ".as_ptr(),
                                        ),
                                        c"\"used\": ".as_ptr(),
                                    ),
                                    zone_allocation_size,
                                ),
                                c", ".as_ptr(),
                            ),
                            c"\"freed\": ".as_ptr(),
                        ),
                        freed_size,
                    ),
                    c"}".as_ptr(),
                );
                total_segment_bytes_allocated =
                    total_segment_bytes_allocated.wrapping_add(zone_segment_bytes_allocated);
                total_zone_allocation_size = total_zone_allocation_size.wrapping_add(zone_allocation_size);
                total_zone_freed_size = total_zone_freed_size.wrapping_add(freed_size);
                __hash_const_iterator::<*mut __hash_node<*const Zone, *const Zone>>::inc(&raw mut begin);
            }
            print_str(out as *mut ostream, c"], ".as_ptr());
        } else {
            // Just calculate total allocated/used memory values.
            let mut begin = UnorderedSetZone::begin_mut(&raw mut (*this).active_zones);
            let end = UnorderedSetZone::end_mut(&raw mut (*this).active_zones);
            while ne_hash_const_iterator::<*const Zone, *const Zone>(begin, end) {
                let zone = *begin.deref();
                total_segment_bytes_allocated =
                    total_segment_bytes_allocated.wrapping_add(Zone::segment_bytes_allocated(zone));
                total_zone_allocation_size =
                    total_zone_allocation_size.wrapping_add(Zone::allocation_size_for_tracing(zone));
                total_zone_freed_size = total_zone_freed_size.wrapping_add(Zone::freed_size_for_tracing(zone));
                __hash_const_iterator::<*mut __hash_node<*const Zone, *const Zone>>::inc(&raw mut begin);
            }
        }
        print_str(
            ostream::shl_usize(
                print_str(
                    print_str(
                        ostream::shl_usize(
                            print_str(
                                print_str(
                                    ostream::shl_usize(
                                        print_str(out as *mut ostream, c"\"allocated\": ".as_ptr()),
                                        total_segment_bytes_allocated,
                                    ),
                                    c", ".as_ptr(),
                                ),
                                c"\"used\": ".as_ptr(),
                            ),
                            total_zone_allocation_size,
                        ),
                        c", ".as_ptr(),
                    ),
                    c"\"freed\": ".as_ptr(),
                ),
                total_zone_freed_size,
            ),
            c"}".as_ptr(),
        );
        ostringstream::str_move(ret, out);
    }
}
