// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/zone-stats.cc, src/compiler/zone-stats.h

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__algorithm::max::max_usize;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::{__tree_iterator_cf5f, __tree_node_73f1};
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{vector_StatsScope_ptr, vector_Zone_ptr};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_Zone_ptr_usize};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

impl ZoneStats_StatsScope {
    pub unsafe fn ctor(this: *mut Self, zone_stats: *mut ZoneStats) {
        (*this).zone_stats_ = zone_stats;
        map_Zone_ptr_usize::ctor(&raw mut (*this).initial_values_);
        (*this).total_allocated_bytes_at_start_ = ZoneStats::GetTotalAllocatedBytes(zone_stats);
        (*this).max_allocated_bytes_ = 0;
        vector_StatsScope_ptr::__Cr_push_back_T_780bf(&raw mut (*(*this).zone_stats_).stats_, this);
        for zone in rt::values(
            vector_Zone_ptr::begin(&raw mut (*(*this).zone_stats_).zones_).__i_,
            vector_Zone_ptr::end(&raw mut (*(*this).zone_stats_).zones_).__i_,
        ) {
            let size = Zone::allocation_size(zone);
            map_Zone_ptr_usize::insert_pair_Zone_ptr_usize_0(
                &raw mut (*this).initial_values_,
                &mut __Cr_make_pair_T_T_525_9be21::<*mut Zone, usize>(zone, size),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_StatsScope_ptr::__Cr_pop_back_a6347(&raw mut (*(*this).zone_stats_).stats_);
        map_Zone_ptr_usize::__Cr_dtor_d75ed(&raw mut (*this).initial_values_);
    }

    pub unsafe fn GetMaxAllocatedBytes(this: *mut Self) -> usize {
        *max_usize(&raw const (*this).max_allocated_bytes_, &Self::GetCurrentAllocatedBytes(this))
    }

    pub unsafe fn GetCurrentAllocatedBytes(this: *mut Self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(
            vector_Zone_ptr::begin(&raw mut (*(*this).zone_stats_).zones_).__i_,
            vector_Zone_ptr::end(&raw mut (*(*this).zone_stats_).zones_).__i_,
        ) {
            total = total.wrapping_add(Zone::allocation_size(zone));
            // Adjust for initial values.
            let it = map_Zone_ptr_usize::__Cr_find_T_395df(&raw mut (*this).initial_values_, &raw const zone);
            if __Cr_op_ne_T_T_c0603::<*mut Zone, usize, __tree_node_73f1>(
                it,
                map_Zone_ptr_usize::end::<__tree_node_73f1>(&raw mut (*this).initial_values_),
            ) {
                total = total.wrapping_sub(
                    (*__map_iterator::<__tree_iterator_cf5f>::__Cr_op_arrow_const_f7497(&raw const it)).second,
                );
            }
        }
        total
    }

    pub unsafe fn GetTotalAllocatedBytes(this: *mut Self) -> usize {
        ZoneStats::GetTotalAllocatedBytes((*this).zone_stats_).wrapping_sub((*this).total_allocated_bytes_at_start_)
    }

    pub unsafe fn ZoneReturned(this: *mut Self, zone: *mut Zone) {
        let current_total = Self::GetCurrentAllocatedBytes(this);
        // Update max.
        (*this).max_allocated_bytes_ = (*this).max_allocated_bytes_.max(current_total);
        // Drop zone from initial value map.
        let it = map_Zone_ptr_usize::__Cr_find_T_395df(&raw mut (*this).initial_values_, &raw const zone);
        if __Cr_op_ne_T_T_c0603::<*mut Zone, usize, __tree_node_73f1>(
            it,
            map_Zone_ptr_usize::end::<__tree_node_73f1>(&raw mut (*this).initial_values_),
        ) {
            map_Zone_ptr_usize::__Cr_erase_T_e90f1::<__tree_node_73f1>(&raw mut (*this).initial_values_, it);
        }
    }
}

impl ZoneStats {
    pub unsafe fn ctor(this: *mut Self, allocator: *mut AccountingAllocator) {
        (*this).zones_ = vector_Zone_ptr::new();
        (*this).stats_ = vector_StatsScope_ptr::new();
        (*this).max_allocated_bytes_ = 0;
        (*this).total_deleted_bytes_ = 0;
        (*this).allocator_ = allocator;
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_StatsScope_ptr::__Cr_dtor_6810b(&raw mut (*this).stats_);
        vector_Zone_ptr::__Cr_dtor_6810b(&raw mut (*this).zones_);
    }

    pub unsafe fn GetMaxAllocatedBytes(this: *const Self) -> usize {
        *max_usize(&raw const (*this).max_allocated_bytes_, &Self::GetCurrentAllocatedBytes(this))
    }

    pub unsafe fn GetCurrentAllocatedBytes(this: *const Self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(
            vector_Zone_ptr::begin_const(&raw const (*this).zones_).__i_,
            vector_Zone_ptr::end_const(&raw const (*this).zones_).__i_,
        ) {
            total = total.wrapping_add(Zone::allocation_size(zone));
        }
        total
    }

    pub unsafe fn GetTotalAllocatedBytes(this: *const Self) -> usize {
        (*this).total_deleted_bytes_.wrapping_add(Self::GetCurrentAllocatedBytes(this))
    }

    pub unsafe fn NewEmptyZone(this: *mut Self, zone_name: *const i8) -> *mut Zone {
        let zone = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::ctor(zone, (*this).allocator_, zone_name);
        vector_Zone_ptr::__Cr_push_back_T_7444b(&raw mut (*this).zones_, zone);
        zone
    }

    pub unsafe fn ReturnZone(this: *mut Self, zone: *mut Zone) {
        let current_total = Self::GetCurrentAllocatedBytes(this);
        // Update max.
        (*this).max_allocated_bytes_ = (*this).max_allocated_bytes_.max(current_total);
        // Update stats.
        for stat_scope in rt::values(
            vector_StatsScope_ptr::begin(&raw mut (*this).stats_).__i_,
            vector_StatsScope_ptr::end(&raw mut (*this).stats_).__i_,
        ) {
            ZoneStats_StatsScope::ZoneReturned(stat_scope, zone);
        }
        // Remove from used.
        let it = __Cr_find_T_T_T_232_a6d55::<Zone>(
            vector_Zone_ptr::begin(&raw mut (*this).zones_),
            vector_Zone_ptr::end(&raw mut (*this).zones_),
            &raw const zone,
        );
        vector_Zone_ptr::__Cr_erase_T_95407(&raw mut (*this).zones_, __wrap_iter::<*const *mut Zone>::new_T_56(it));
        let v_1 = Zone::allocation_size(zone);
        (*this).total_deleted_bytes_ = (*this).total_deleted_bytes_.wrapping_add(v_1);
        if !zone.is_null() {
            Zone::dtor(zone);
            rt::operator_delete(zone as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStats {
    pub zones_: vector_Zone_ptr,
    pub stats_: vector_StatsScope_ptr,
    pub max_allocated_bytes_: usize,
    pub total_deleted_bytes_: usize,
    pub allocator_: *mut AccountingAllocator,
}

impl rt::Destroy for ZoneStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStats) { ZoneStats::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStats_Scope {
    pub zone_name_: *const i8,
    pub zone_stats_: *mut ZoneStats,
    pub zone_: *mut Zone,
    pub support_zone_compression_: bool,
}

impl rt::Destroy for ZoneStats_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStats_Scope) { ZoneStats_Scope::dtor(this) }
}

impl ZoneStats_Scope {
    #[inline]
    pub unsafe fn new(zone_stats: *mut ZoneStats, zone_name: *const i8, support_zone_compression: bool) -> Self {
        Self {
            zone_name_: zone_name,
            zone_stats_: zone_stats,
            zone_: std::ptr::null_mut::<Zone>(),
            support_zone_compression_: support_zone_compression,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).zone_name_ = (*other).zone_name_;
        (*this).zone_stats_ = (*other).zone_stats_;
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).support_zone_compression_ = (*other).support_zone_compression_;
        __Cr_swap_T_T_41_4e003::<*mut Zone>(&raw mut (*this).zone_, &raw mut (*other).zone_);
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone {
        if (*this).zone_.is_null() {
            (*this).zone_ = ZoneStats::NewEmptyZone((*this).zone_stats_, (*this).zone_name_);
        }
        (*this).zone_
    }

    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if !(*this).zone_.is_null() {
            ZoneStats::ReturnZone((*this).zone_stats_, (*this).zone_);
        }
        (*this).zone_ = std::ptr::null_mut::<Zone>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStats_StatsScope {
    pub zone_stats_: *mut ZoneStats,
    pub initial_values_: map_Zone_ptr_usize,
    pub total_allocated_bytes_at_start_: usize,
    pub max_allocated_bytes_: usize,
}

impl rt::Destroy for ZoneStats_StatsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStats_StatsScope) { ZoneStats_StatsScope::dtor(this) }
}
