// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/accounting-allocator.cc, src/zone/accounting-allocator.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{GB, KB};
use crate::include::v8_platform::{PageAllocator, PageAllocator_AllocationHint};
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_9263};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_VirtualMemory_0};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_set::unordered_set_const_Zone_ptr;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{IsAligned_usize_usize, RoundUp_usize};
use crate::src::base::platform::memory::AllocationResult;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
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
    pub unsafe fn GetOrCreateMemoryForSegment(
        ret: *mut __Cr_optional_695cf<VirtualMemory, __optional_move_base_VirtualMemory_0>,
        isolate: *mut Isolate,
        bytes: usize,
    ) {
        // Only consult the pool if the size is exactly the zone page size. Larger
        // sizes may be required and just bypass the pool.
        if bytes == Self::kMinZonePageSize {
            MemoryPool::RemoveZoneReservation(ret, IsolateGroup::memory_pool(IsolateGroup::current()), isolate);
            let _maybe_reservation = rt::guard(ret);
            if __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_to_bool_const_a5a8d(ret)
            {
                core::mem::forget(_maybe_reservation);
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
            *ret = __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        rt::check!(
            IsAligned_usize_usize(VirtualMemory::address(memory), Self::kMinZonePageAlignment),
            V8_Fatal,
            c"IsAligned(memory.address(), kMinZonePageAlignment)"
        );
        __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::ctor_VirtualMemory_0(ret, memory);
    }

    #[inline]
    pub unsafe fn AllocateSegment(isolate: *mut Isolate, mut bytes: usize) -> AllocationResult<*mut rt::c_void> {
        if bytes >= ManagedZones_AllocateSegment_kMaxSize {
            return AllocationResult::<*mut rt::c_void> { ptr: std::ptr::null_mut::<rt::c_void>(), count: bytes };
        }
        let mut memory: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        bytes = RoundUp_usize(bytes, Self::kMinZonePageSize as isize);
        let mut maybe_reservation = rt::room!(__Cr_optional_695cf<VirtualMemory, __optional_move_base_VirtualMemory_0>);
        Self::GetOrCreateMemoryForSegment(&raw mut maybe_reservation, isolate, bytes);
        let _maybe_reservation = rt::guard(&raw mut maybe_reservation);
        if __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_to_bool_const_a5a8d(
            &raw const maybe_reservation,
        ) {
            rt::local!(reservation, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(
                reservation,
                __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_value_cdb01(
                    &raw mut maybe_reservation,
                ),
            );
            let _reservation = rt::guard(reservation);
            memory = VirtualMemory::address(reservation) as *mut rt::c_void;
            // Don't let the reservation be freed by destructor. From now on the
            // reservation will be managed via a pair {memory, bytes}.
            VirtualMemory::Reset(reservation);
        }
        AllocationResult::<*mut rt::c_void> { ptr: memory, count: bytes }
    }
}

pub const ManagedZones_AllocateSegment_kMaxSize: usize = 2 * GB as usize;

impl ManagedZones {
    #[inline]
    pub unsafe fn AllocateSegmentWithRetry(isolate: *mut Isolate, bytes: usize) -> AllocationResult<*mut rt::c_void> {
        let mut result = AllocationResult::<*mut rt::c_void> { ptr: std::ptr::null_mut::<rt::c_void>(), count: 0 };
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
        // Reservation will be automatically freed here otherwise.
    }

    pub const kMinZonePageSize: usize = (512 * KB) as usize;

    pub const kMinZonePageAlignment: usize = (16 * KB) as usize;
}

impl AccountingAllocator {
    /// TODO(409953791): Consider making this constructor private. We have several
    /// places where we create an ad-hoc `AccountingAllocator` only for creating a
    /// single, temporary Zone where we should instead use some already available
    /// allocator. Increasing the API friction might help reducing the number of
    /// allocator instances.
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Isolate_ptr(this, std::ptr::null_mut::<Isolate>()); }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const AccountingAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).current_memory_usage_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).max_memory_usage_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const AccountingAllocator_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Allocates a new segment. Returns nullptr on failed allocation.
    pub unsafe fn AllocateSegment(this: *mut Self, requested_bytes: usize) -> *mut Segment {
        let use_managed_memory_for_isolate =
            !(*this).isolate_.is_null() || (*v8_flags.p()).managed_zone_memory_for_isolate_independent_memory.to_bool();
        let memory: AllocationResult<*mut rt::c_void> =
            if (*v8_flags.p()).managed_zone_memory.to_bool() && use_managed_memory_for_isolate {
                ManagedZones::AllocateSegmentWithRetry((*this).isolate_, requested_bytes)
            } else {
                AllocAtLeastWithRetry(requested_bytes)
            };
        if memory.ptr.is_null() {
            return std::ptr::null_mut::<Segment>();
        }
        let current = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).current_memory_usage_.base,
            memory.count,
            memory_order_relaxed,
        )
        .wrapping_add(memory.count);
        let mut max = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_memory_usage_.base.base,
            memory_order_relaxed,
        );
        while current > max
            && !__atomic_base_usize_0::compare_exchange_weak(
                &raw mut (*this).max_memory_usage_.base.base,
                &raw mut max,
                current,
                memory_order_relaxed,
            )
        {
            // {max} was updated by {compare_exchange_weak}; retry.
        }
        rt::new_at(memory.ptr as *mut Segment, Segment::new(memory.count))
    }

    /// Return unneeded segments to either insert them into the pool or release
    /// them if the pool is already full or memory pressure is high.
    pub unsafe fn ReturnSegment(this: *mut Self, segment: *mut Segment) {
        Segment::ZapContents(segment);
        let segment_size = Segment::total_size(segment);
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).current_memory_usage_.base,
            segment_size,
            memory_order_relaxed,
        );
        Segment::ZapHeader(segment);
        let use_managed_memory_for_isolate =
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
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        unordered_set_const_Zone_ptr::__Cr_insert_T_84699(&raw mut (*this).active_zones_, &raw const zone);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).nesting_depth_.base, 0);
    }

    pub unsafe fn TraceZoneDestructionImpl(this: *mut Self, zone: *const Zone) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        Self::UpdateMemoryTrafficAndReportMemoryUsage(this, Zone::segment_bytes_allocated(zone));
        unordered_set_const_Zone_ptr::erase_Zone_ptr_ref(&raw mut (*this).active_zones_, &raw const zone);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_dec_i32_5636d(&raw mut (*this).nesting_depth_.base, 0);
    }

    pub unsafe fn TraceAllocateSegmentImpl(this: *mut Self, segment: *mut Segment) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        Self::UpdateMemoryTrafficAndReportMemoryUsage(this, Segment::total_size(segment));
    }

    pub unsafe fn UpdateMemoryTrafficAndReportMemoryUsage(this: *mut Self, memory_traffic_delta: usize) {
        if !(*v8_flags.p()).trace_zone_stats.to_bool()
            && (__atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*TracingFlags_zone_stats.p()).base.base,
                memory_order_relaxed,
            ) & TracingCategoryObserver::ENABLED_BY_TRACING)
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
            PrintF(
                c"{\"type\": \"v8-zone-trace\", \"stats\": %s}\n".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295(trace_str)),
            );
        }
        if (__atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_zone_stats.p()).base.base,
            memory_order_relaxed,
        ) & TracingCategoryObserver::ENABLED_BY_TRACING)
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
            let mut first = true;
            let mut begin_1 = unordered_set_const_Zone_ptr::__Cr_begin_aca29(&raw mut (*this).active_zones_);
            let end_1 = unordered_set_const_Zone_ptr::__Cr_end_58833(&raw mut (*this).active_zones_);
            while __Cr_op_ne_T_T_abc4b::<*const Zone, *const Zone>(begin_1, end_1) {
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
            let mut begin_2 = unordered_set_const_Zone_ptr::__Cr_begin_aca29(&raw mut (*this).active_zones_);
            let end_2 = unordered_set_const_Zone_ptr::__Cr_end_58833(&raw mut (*this).active_zones_);
            while __Cr_op_ne_T_T_abc4b::<*const Zone, *const Zone>(begin_2, end_2) {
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
    pub current_memory_usage_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub max_memory_usage_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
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
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).current_memory_usage_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn GetMaxMemoryUsage(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).max_memory_usage_.base.base,
            memory_order_relaxed,
        )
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

/// TODO(479122452): Consider merging this into `AccountingAllocator`,
/// or at least use `TracingAccountingAllocator` in more places instead.
/// As of 2026-01, we are often creating Zones from `AccountingAllocator`s,
/// which then don't appear in the tracing output of `--trace-zone-stats`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingAccountingAllocator {
    pub base: AccountingAllocator,
    pub nesting_depth_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub mutex_: Mutex,
    pub active_zones_: unordered_set_const_Zone_ptr,
    /// This value is increased on both allocations and deallocations.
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
        type_info: std::ptr::null(),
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
        (*this).nesting_depth_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).active_zones_ = unordered_set_const_Zone_ptr::new();
        (*this).memory_traffic_since_last_report_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TracingAccountingAllocator_VTABLE.0.0.slots as *const rt::Table;
        unordered_set_const_Zone_ptr::__Cr_dtor_eee2f(&raw mut (*this).active_zones_);
        Mutex::dtor(&raw mut (*this).mutex_);
        AccountingAllocator::dtor(this as *mut AccountingAllocator);
    }
}
