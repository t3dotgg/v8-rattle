// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/zone-stats.cc, src/compiler/zone-stats.h

use crate::include::v8_maybe::Destroy;
use crate::lib::algorithm::{find_wrap_iter, max};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{MapIteratorUsizeZone, MapUsizeZone, ne};
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeUsizeZone;
use crate::lib::utility::{make_pair, swap_mut};
use crate::lib::vector::vector;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStats {
    pub zones: vector<*mut Zone, allocator<*mut Zone>>,
    pub stats: vector<*mut StatsScope, allocator<*mut StatsScope>>,
    pub max_allocated_bytes: usize,
    pub total_deleted_bytes: usize,
    pub allocator: *mut AccountingAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsScope {
    pub zone_name: *const i8,
    pub zone_stats: *mut ZoneStats,
    pub zone: *mut Zone,
    pub support_zone_compression: bool,
}

impl ZoneStatsScope {
    #[inline]
    pub unsafe fn new(zone_stats: *mut ZoneStats, zone_name: *const i8, support_zone_compression: bool) -> Self {
        Self { zone_name, zone_stats, zone: std::ptr::null_mut::<Zone>(), support_zone_compression }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::dispose(this); }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).zone_name = (*other).zone_name;
        (*this).zone_stats = (*other).zone_stats;
        (*this).zone = std::ptr::null_mut::<Zone>();
        (*this).support_zone_compression = (*other).support_zone_compression;
        swap_mut::<*mut Zone>(&raw mut (*this).zone, &raw mut (*other).zone);
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone {
        if (*this).zone.is_null() {
            (*this).zone = ZoneStats::new_empty_zone((*this).zone_stats, (*this).zone_name);
        }
        (*this).zone
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if !(*this).zone.is_null() {
            ZoneStats::return_zone((*this).zone_stats, (*this).zone);
        }
        (*this).zone = std::ptr::null_mut::<Zone>();
    }
}

impl rt::Destroy for ZoneStatsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStatsScope) { ZoneStatsScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsScope {
    pub zone_stats: *mut ZoneStats,
    pub initial_values: MapUsizeZone,
    pub total_allocated_bytes_at_start: usize,
    pub max_allocated_bytes: usize,
}

impl rt::Destroy for StatsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsScope) { StatsScope::destroy(this) }
}

impl rt::Destroy for ZoneStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStats) { ZoneStats::destroy(this) }
}

impl StatsScope {
    pub unsafe fn construct(this: *mut Self, zone_stats: *mut ZoneStats) {
        (*this).zone_stats = zone_stats;
        MapUsizeZone::construct(&raw mut (*this).initial_values);
        (*this).total_allocated_bytes_at_start = ZoneStats::get_total_allocated_bytes(zone_stats);
        (*this).max_allocated_bytes = 0;
        vector::<*mut Self, allocator<*mut Self>>::push_back_move(&raw mut (*(*this).zone_stats).stats, this);
        for zone in rt::values(
            vector::<*mut Zone, allocator<*mut Zone>>::begin_mut(&raw mut (*(*this).zone_stats).zones).__i,
            vector::<*mut Zone, allocator<*mut Zone>>::end_mut(&raw mut (*(*this).zone_stats).zones).__i,
        ) {
            let size = Zone::allocation_size(zone);
            MapUsizeZone::insert_pair(&raw mut (*this).initial_values, &mut make_pair::<*mut Zone, usize>(zone, size));
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Self, allocator<*mut Self>>::pop_back(&raw mut (*(*this).zone_stats).stats);
        MapUsizeZone::destroy_2::<allocator<TreeNodeUsizeZone>>(&raw mut (*this).initial_values);
    }
}

rt::forward!(StatsScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl StatsScope {
    pub unsafe fn get_max_allocated_bytes(this: *mut Self) -> usize {
        *max::<usize>(&raw const (*this).max_allocated_bytes, &Self::get_current_allocated_bytes(this))
    }

    pub unsafe fn get_current_allocated_bytes(this: *mut Self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(
            vector::<*mut Zone, allocator<*mut Zone>>::begin_mut(&raw mut (*(*this).zone_stats).zones).__i,
            vector::<*mut Zone, allocator<*mut Zone>>::end_mut(&raw mut (*(*this).zone_stats).zones).__i,
        ) {
            total = total.wrapping_add(Zone::allocation_size(zone));
            // Adjust for initial values.
            let it = MapUsizeZone::find_mut_2(&raw mut (*this).initial_values, &raw const zone);
            if ne::<*mut Zone, usize, TreeNodeUsizeZone>(it, MapUsizeZone::end_mut(&raw mut (*this).initial_values)) {
                total = total.wrapping_sub((*MapIteratorUsizeZone::arrow(&raw const it)).second);
            }
        }
        total
    }

    pub unsafe fn get_total_allocated_bytes(this: *mut Self) -> usize {
        ZoneStats::get_total_allocated_bytes((*this).zone_stats).wrapping_sub((*this).total_allocated_bytes_at_start)
    }

    pub unsafe fn zone_returned(this: *mut Self, zone: *mut Zone) {
        let current_total = Self::get_current_allocated_bytes(this);
        // Update max.
        (*this).max_allocated_bytes = (*this).max_allocated_bytes.max(current_total);
        // Drop zone from initial value map.
        let it = MapUsizeZone::find_mut_2(&raw mut (*this).initial_values, &raw const zone);
        if ne::<*mut Zone, usize, TreeNodeUsizeZone>(it, MapUsizeZone::end_mut(&raw mut (*this).initial_values)) {
            MapUsizeZone::erase_tree_iterator::<TreeNodeUsizeZone>(&raw mut (*this).initial_values, it);
        }
    }
}

impl ZoneStats {
    pub unsafe fn construct(this: *mut Self, allocator: *mut AccountingAllocator) {
        (*this).zones = vector::<*mut Zone, allocator<*mut Zone>>::new();
        (*this).stats = vector::<*mut StatsScope, allocator<*mut StatsScope>>::new();
        (*this).max_allocated_bytes = 0;
        (*this).total_deleted_bytes = 0;
        (*this).allocator = allocator;
    }

    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut StatsScope, allocator<*mut StatsScope>>::destroy(&raw mut (*this).stats);
        vector::<*mut Zone, allocator<*mut Zone>>::destroy(&raw mut (*this).zones);
    }

    pub unsafe fn get_max_allocated_bytes(this: *const Self) -> usize {
        *max::<usize>(&raw const (*this).max_allocated_bytes, &Self::get_current_allocated_bytes(this))
    }

    pub unsafe fn get_current_allocated_bytes(this: *const Self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(
            vector::<*mut Zone, allocator<*mut Zone>>::begin(&raw const (*this).zones).__i,
            vector::<*mut Zone, allocator<*mut Zone>>::end(&raw const (*this).zones).__i,
        ) {
            total = total.wrapping_add(Zone::allocation_size(zone));
        }
        total
    }

    pub unsafe fn get_total_allocated_bytes(this: *const Self) -> usize {
        (*this).total_deleted_bytes.wrapping_add(Self::get_current_allocated_bytes(this))
    }

    pub unsafe fn new_empty_zone(this: *mut Self, zone_name: *const i8) -> *mut Zone {
        let zone = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::construct(zone, (*this).allocator, zone_name);
        vector::<*mut Zone, allocator<*mut Zone>>::push_back_copy(&raw mut (*this).zones, zone);
        zone
    }

    pub unsafe fn return_zone(this: *mut Self, zone: *mut Zone) {
        let current_total = Self::get_current_allocated_bytes(this);
        // Update max.
        (*this).max_allocated_bytes = (*this).max_allocated_bytes.max(current_total);
        // Update stats.
        for stat_scope in rt::values(
            vector::<*mut StatsScope, allocator<*mut StatsScope>>::begin_mut(&raw mut (*this).stats).__i,
            vector::<*mut StatsScope, allocator<*mut StatsScope>>::end_mut(&raw mut (*this).stats).__i,
        ) {
            StatsScope::zone_returned(stat_scope, zone);
        }
        // Remove from used.
        let it = find_wrap_iter::<*mut *mut Zone, *mut Zone>(
            vector::<*mut Zone, allocator<*mut Zone>>::begin_mut(&raw mut (*this).zones),
            vector::<*mut Zone, allocator<*mut Zone>>::end_mut(&raw mut (*this).zones),
            &raw const zone,
        );
        vector::<*mut Zone, allocator<*mut Zone>>::erase_ptr(
            &raw mut (*this).zones,
            __wrap_iter::<*const *mut Zone>::from_ptr(it),
        );
        let v = Zone::allocation_size(zone);
        (*this).total_deleted_bytes = (*this).total_deleted_bytes.wrapping_add(v);
        if !zone.is_null() {
            Zone::destroy(zone);
            rt::operator_delete(zone as *mut rt::c_void);
        }
    }
}
