// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/accounting-allocator.cc, src/zone/accounting-allocator.h

use crate::include::v8_internal::{GB, KB};
use crate::include::v8_platform::{PageAllocator, PageAllocator_AllocationHint};
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, __atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{IsAligned_usize_usize, RoundUp_usize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::platform::memory::AllocationResult_void_ptr;
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_9263, op_ne___hash_const_iterator_9263_ref};
use crate::src::copies::lib::__optional::optional::optional_VirtualMemory;
use crate::src::copies::lib::unordered_set::unordered_set_const_Zone_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::memory_pool::MemoryPool;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::logging::tracing_flags::{TracingFlags, TracingFlags_zone_stats};
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::allocation::{
    AllocAtLeastWithRetry, GetPlatformPageAllocator, OnCriticalMemoryPressure, VirtualMemory,
};
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_segment::Segment;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedZones {
    pub _empty: u8,
}

impl ManagedZones {
    #[inline]
    pub unsafe fn GetOrCreateMemoryForSegment(ret: *mut optional_VirtualMemory, isolate: *mut Isolate, bytes: usize) {
        // Only consult the pool if the size is exactly the zone page size. Larger
        // sizes may be required and just bypass the pool.
        if bytes == Self::kMinZonePageSize {
            MemoryPool::RemoveZoneReservation(ret, IsolateGroup::memory_pool(IsolateGroup::current()), isolate);
            let _maybe_reservation = rt::guard(ret);
            if optional_VirtualMemory::to_bool(ret) {
                _maybe_reservation.forget();
                return;
            }
        }
        let platform_page_allocator = GetPlatformPageAllocator();
        rt::local!(memory, VirtualMemory);
        VirtualMemory::ctor_PageAllocator_ptr(
            memory,
            platform_page_allocator,
            bytes,
            PageAllocator_AllocationHint::new(),
            Self::kMinZonePageAlignment,
            PageAllocator::kReadWrite,
        );
        let _memory = rt::guard(memory);
        if !VirtualMemory::IsReserved(memory) {
            *ret = optional_VirtualMemory::new_nullopt_t(nullopt);
            return;
        }
        rt::check!(
            IsAligned_usize_usize(VirtualMemory::address(memory), Self::kMinZonePageAlignment),
            V8_Fatal,
            c"IsAligned(memory.address(), kMinZonePageAlignment)"
        );
        optional_VirtualMemory::ctor_VirtualMemory_0(ret, memory);
    }

    #[inline]
    pub unsafe fn AllocateSegment(isolate: *mut Isolate, mut bytes: usize) -> AllocationResult_void_ptr {
        if bytes >= ManagedZones_AllocateSegment_kMaxSize {
            return AllocationResult_void_ptr { ptr: std::ptr::null_mut::<rt::c_void>(), count: bytes };
        }
        let mut memory: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        bytes = RoundUp_usize(bytes, Self::kMinZonePageSize as isize);
        let mut maybe_reservation = rt::room!(optional_VirtualMemory);
        Self::GetOrCreateMemoryForSegment(&raw mut maybe_reservation, isolate, bytes);
        let _maybe_reservation = rt::guard(&raw mut maybe_reservation);
        if optional_VirtualMemory::to_bool(&raw const maybe_reservation) {
            rt::local!(reservation, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(
                reservation,
                optional_VirtualMemory::value(&raw mut maybe_reservation),
            );
            let _reservation = rt::guard(reservation);
            memory = VirtualMemory::address(reservation) as *mut rt::c_void;
            // Don't let the reservation be freed by destructor. From now on the
            // reservation will be managed via a pair {memory, bytes}.
            VirtualMemory::Reset(reservation);
        }
        AllocationResult_void_ptr { ptr: memory, count: bytes }
    }
}

pub const ManagedZones_AllocateSegment_kMaxSize: usize = 2 * GB as usize;

impl ManagedZones {
    #[inline]
    pub unsafe fn AllocateSegmentWithRetry(isolate: *mut Isolate, bytes: usize) -> AllocationResult_void_ptr {
        let mut result = AllocationResult_void_ptr { ptr: std::ptr::null_mut::<rt::c_void>(), count: 0 };
        for _ in 0..ManagedZones_AllocateSegmentWithRetry_kAllocationTries {
            result = Self::AllocateSegment(isolate, bytes);
            if !result.ptr.is_null() {
                break;
            }
            OnCriticalMemoryPressure();
        }
        result
    }
}

pub const ManagedZones_AllocateSegmentWithRetry_kAllocationTries: usize = 2;

impl ManagedZones {
    #[inline]
    pub unsafe fn ReturnSegment(isolate: *mut Isolate, memory: *mut rt::c_void, bytes: usize) {
        let mut reservation = VirtualMemory::new(GetPlatformPageAllocator(), memory as usize, bytes);
        let _reservation = rt::guard(&raw mut reservation);
        if VirtualMemory::size(&raw const reservation) == Self::kMinZonePageSize {
            {
                rt::temp!(t_1, VirtualMemory);
                MemoryPool::AddZoneReservation(IsolateGroup::memory_pool(IsolateGroup::current()), isolate, {
                    VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), &raw mut reservation);
                    t_1.live()
                });
            }
        }
    }

    pub const kMinZonePageSize: usize = (512 * KB) as usize;

    pub const kMinZonePageAlignment: usize = (16 * KB) as usize;
}

impl AccountingAllocator {
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, std::ptr::null_mut::<Isolate>()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const AccountingAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).current_memory_usage_ = atomic_usize::new_usize(0);
        (*this).max_memory_usage_ = atomic_usize::new_usize(0);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const AccountingAllocator_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn AllocateSegment(this: *mut Self, requested_bytes: usize) -> *mut Segment {
        let mut memory = AllocationResult_void_ptr::new();
        let use_managed_memory_for_isolate: bool =
            !(*this).isolate_.is_null() || (*v8_flags.p()).managed_zone_memory_for_isolate_independent_memory.to_bool();
        if (*v8_flags.p()).managed_zone_memory.to_bool() && use_managed_memory_for_isolate {
            memory = ManagedZones::AllocateSegmentWithRetry((*this).isolate_, requested_bytes);
        } else {
            memory = AllocAtLeastWithRetry(requested_bytes);
        }
        if memory.ptr.is_null() {
            return std::ptr::null_mut::<Segment>();
        }
        let current: usize = __atomic_base_usize_1::fetch_add(
            &raw mut (*this).current_memory_usage_.base,
            memory.count,
            memory_order_relaxed,
        )
        .wrapping_add(memory.count);
        let mut max = __atomic_base_usize_0::load(&raw const (*this).max_memory_usage_.base.base, memory_order_relaxed);
        while current > max
            && !__atomic_base_usize_0::compare_exchange_weak(
                &raw mut (*this).max_memory_usage_.base.base,
                &raw mut max,
                current,
                memory_order_relaxed,
            )
        {}
        rt::new_at(memory.ptr as *mut Segment, Segment::new(memory.count))
    }

    pub unsafe fn ReturnSegment(this: *mut Self, segment: *mut Segment) {
        Segment::ZapContents(segment);
        let segment_size = Segment::total_size(segment);
        __atomic_base_usize_1::fetch_sub(
            &raw mut (*this).current_memory_usage_.base,
            segment_size,
            memory_order_relaxed,
        );
        Segment::ZapHeader(segment);
        let use_managed_memory_for_isolate: bool =
            !(*this).isolate_.is_null() || (*v8_flags.p()).managed_zone_memory_for_isolate_independent_memory.to_bool();
        if (*v8_flags.p()).managed_zone_memory.to_bool() && use_managed_memory_for_isolate {
            ManagedZones::ReturnSegment((*this).isolate_, segment as *mut rt::c_void, segment_size);
        } else {
            rt::free(segment as *mut rt::c_void);
        }
    }
}

impl TracingAccountingAllocator {
    pub unsafe fn TraceZoneCreationImpl(this: *mut Self, zone: *const Zone) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        unordered_set_const_Zone_ptr::insert(&raw mut (*this).active_zones_, &raw const zone);
        __atomic_base_usize_1::op_post_inc(&raw mut (*this).nesting_depth_.base, 0);
    }

    pub unsafe fn TraceZoneDestructionImpl(this: *mut Self, zone: *const Zone) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        Self::UpdateMemoryTrafficAndReportMemoryUsage(this, Zone::segment_bytes_allocated(zone));
        unordered_set_const_Zone_ptr::erase(&raw mut (*this).active_zones_, &raw const zone);
        __atomic_base_usize_1::op_post_dec(&raw mut (*this).nesting_depth_.base, 0);
    }

    pub unsafe fn TraceAllocateSegmentImpl(this: *mut Self, segment: *mut Segment) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        Self::UpdateMemoryTrafficAndReportMemoryUsage(this, Segment::total_size(segment));
    }

    pub unsafe fn UpdateMemoryTrafficAndReportMemoryUsage(this: *mut Self, memory_traffic_delta: usize) {
        if !(*v8_flags.p()).trace_zone_stats.to_bool()
            && (__atomic_base_u32_0::load(&raw const (*TracingFlags_zone_stats.p()).base.base, memory_order_relaxed)
                & TracingCategoryObserver::ENABLED_BY_TRACING)
                == 0
        {
            // Don't print anything if the zone tracing was enabled only because of
            // v8_flags.trace_zone_type_stats.
            return;
        }
        (*this).memory_traffic_since_last_report_ =
            (*this).memory_traffic_since_last_report_.wrapping_add(memory_traffic_delta);
        if (*this).memory_traffic_since_last_report_ < (*v8_flags.p()).zone_stats_tolerance.to_usize() {
            return;
        }
        (*this).memory_traffic_since_last_report_ = 0;
        rt::local!(trace_str, string);
        Self::Dump(trace_str, this, true);
        let _trace_str = rt::guard(trace_str);
        if (*v8_flags.p()).trace_zone_stats.to_bool() {
            PrintF(c"{\"type\": \"v8-zone-trace\", \"stats\": %s}\n".as_ptr(), rt::va!(string::c_str(trace_str)));
        }
        if (__atomic_base_u32_0::load(&raw const (*TracingFlags_zone_stats.p()).base.base, memory_order_relaxed)
            & TracingCategoryObserver::ENABLED_BY_TRACING)
            != 0
        {}
    }

    pub unsafe fn Dump(ret: *mut string, this: *mut Self, dump_details: bool) {
        rt::local!(out, ostringstream);
        ostringstream::ctor(out);
        let _out = rt::guard(out);
        // Note: Neither isolate nor zones are locked, so be careful with accesses
        // as the allocator is potentially used on a concurrent thread.
        if !AccountingAllocator::isolate(this as *const AccountingAllocator).is_null() {
            let time =
                Isolate::time_millis_since_init(AccountingAllocator::isolate(this as *const AccountingAllocator));
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_f64(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"{".as_ptr()),
                                    c"\"isolate\": \"".as_ptr(),
                                ),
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
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"{".as_ptr()),
                c"\"isolate\": null, ".as_ptr(),
            );
        }
        let mut total_segment_bytes_allocated: usize = 0;
        let mut total_zone_allocation_size: usize = 0;
        let mut total_zone_freed_size: usize = 0;
        if dump_details {
            // Print detailed zone stats if memory usage changes direction.
            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"\"zones\": [".as_ptr());
            let mut first: bool = true;
            let mut begin_1 = unordered_set_const_Zone_ptr::begin(&raw mut (*this).active_zones_);
            let end_1 = unordered_set_const_Zone_ptr::end(&raw mut (*this).active_zones_);
            while op_ne___hash_const_iterator_9263_ref(begin_1, end_1) {
                let zone = *begin_1.op_deref();
                let zone_segment_bytes_allocated = Zone::segment_bytes_allocated(zone);
                let zone_allocation_size = Zone::allocation_size_for_tracing(zone);
                let freed_size = Zone::freed_size_for_tracing(zone);
                if first {
                    first = false;
                } else {
                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c", ".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_usize(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    out as *mut ostream,
                                                                    c"{".as_ptr(),
                                                                ),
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
                __hash_const_iterator_9263::op_inc(&raw mut begin_1);
            }
            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"], ".as_ptr());
        } else {
            // Just calculate total allocated/used memory values.
            let mut begin_2 = unordered_set_const_Zone_ptr::begin(&raw mut (*this).active_zones_);
            let end_2 = unordered_set_const_Zone_ptr::end(&raw mut (*this).active_zones_);
            while op_ne___hash_const_iterator_9263_ref(begin_2, end_2) {
                let zone = *begin_2.op_deref();
                total_segment_bytes_allocated =
                    total_segment_bytes_allocated.wrapping_add(Zone::segment_bytes_allocated(zone));
                total_zone_allocation_size =
                    total_zone_allocation_size.wrapping_add(Zone::allocation_size_for_tracing(zone));
                total_zone_freed_size = total_zone_freed_size.wrapping_add(Zone::freed_size_for_tracing(zone));
                __hash_const_iterator_9263::op_inc(&raw mut begin_2);
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"\"allocated\": ".as_ptr()),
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
        ostringstream::str_(ret, out);
    }
}

pub static AccountingAllocator_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal19AccountingAllocatorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccountingAllocator_vtable {
    pub destroy: unsafe fn(*mut AccountingAllocator),
    pub delete: unsafe fn(*mut AccountingAllocator),
    pub TraceZoneCreationImpl: unsafe fn(*mut AccountingAllocator, *const Zone),
    pub TraceZoneDestructionImpl: unsafe fn(*mut AccountingAllocator, *const Zone),
    pub TraceAllocateSegmentImpl: unsafe fn(*mut AccountingAllocator, *mut Segment),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccountingAllocator {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub current_memory_usage_: atomic_usize,
    pub max_memory_usage_: atomic_usize,
}

impl rt::Destroy for AccountingAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccountingAllocator) { AccountingAllocator::dtor(this) }
}

pub static AccountingAllocator_VTABLE: rt::Const<(rt::VTable<AccountingAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccountingAllocator_vtable {
            destroy: AccountingAllocator::dtor,
            delete: |p0| unsafe {
                AccountingAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceZoneCreationImpl: AccountingAllocator::TraceZoneCreationImpl,
            TraceZoneDestructionImpl: AccountingAllocator::TraceZoneDestructionImpl,
            TraceAllocateSegmentImpl: AccountingAllocator::TraceAllocateSegmentImpl,
        },
    },));

impl AccountingAllocator {
    #[inline]
    pub unsafe fn GetCurrentMemoryUsage(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).current_memory_usage_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn GetMaxMemoryUsage(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).max_memory_usage_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn TraceZoneCreation(this: *mut Self, zone: *const Zone) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        ((**(this as *const *const AccountingAllocator_vtable)).TraceZoneCreationImpl)(this, zone);
    }

    #[inline]
    pub unsafe fn TraceZoneDestruction(this: *mut Self, zone: *const Zone) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        ((**(this as *const *const AccountingAllocator_vtable)).TraceZoneDestructionImpl)(this, zone);
    }

    #[inline]
    pub unsafe fn TraceAllocateSegment(this: *mut Self, segment: *mut Segment) {
        if !TracingFlags::is_zone_stats_enabled() {
            return;
        }
        ((**(this as *const *const AccountingAllocator_vtable)).TraceAllocateSegmentImpl)(this, segment);
    }

    #[inline]
    pub unsafe fn TraceZoneCreationImpl(this: *mut Self, zone: *const Zone) {}

    #[inline]
    pub unsafe fn TraceZoneDestructionImpl(this: *mut Self, zone: *const Zone) {}

    #[inline]
    pub unsafe fn TraceAllocateSegmentImpl(this: *mut Self, segment: *mut Segment) {}

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

pub static TracingAccountingAllocator_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal26TracingAccountingAllocatorE", AccountingAllocator_TYPE_INFO.p()),
);

// TODO(479122452): Consider merging this into `AccountingAllocator`,
// or at least use `TracingAccountingAllocator` in more places instead.
// As of 2026-01, we are often creating Zones from `AccountingAllocator`s,
// which then don't appear in the tracing output of `--trace-zone-stats`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingAccountingAllocator {
    pub base: AccountingAllocator,
    pub nesting_depth_: atomic_usize,
    pub mutex_: Mutex,
    pub active_zones_: unordered_set_const_Zone_ptr,
    // This value is increased on both allocations and deallocations.
    pub memory_traffic_since_last_report_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingAccountingAllocator_vtable {
    pub destroy: unsafe fn(*mut TracingAccountingAllocator),
    pub delete: unsafe fn(*mut TracingAccountingAllocator),
    pub TraceZoneCreationImpl: unsafe fn(*mut TracingAccountingAllocator, *const Zone),
    pub TraceZoneDestructionImpl: unsafe fn(*mut TracingAccountingAllocator, *const Zone),
    pub TraceAllocateSegmentImpl: unsafe fn(*mut TracingAccountingAllocator, *mut Segment),
}

pub static TracingAccountingAllocator_VTABLE: rt::Const<(rt::VTable<TracingAccountingAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TracingAccountingAllocator_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TracingAccountingAllocator_vtable {
            destroy: TracingAccountingAllocator::dtor,
            delete: |p0| unsafe {
                TracingAccountingAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceZoneCreationImpl: TracingAccountingAllocator::TraceZoneCreationImpl,
            TraceZoneDestructionImpl: TracingAccountingAllocator::TraceZoneDestructionImpl,
            TraceAllocateSegmentImpl: TracingAccountingAllocator::TraceAllocateSegmentImpl,
        },
    },));

impl TracingAccountingAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        AccountingAllocator::ctor_Isolate_ptr(this as *mut AccountingAllocator, isolate);
        (*this).base.vptr = &raw const TracingAccountingAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).nesting_depth_ = atomic_usize::new_usize(0);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).active_zones_ = unordered_set_const_Zone_ptr::new();
        (*this).memory_traffic_since_last_report_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TracingAccountingAllocator_VTABLE.0.0.slots as *const rt::Table;
        unordered_set_const_Zone_ptr::dtor(&raw mut (*this).active_zones_);
        Mutex::dtor(&raw mut (*this).mutex_);
        AccountingAllocator::dtor(this as *mut AccountingAllocator);
    }
}
