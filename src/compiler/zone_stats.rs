// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/zone-stats.cc, src/compiler/zone-stats.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::algorithm::{find_ptr___wrap_iter_2, max};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{MapUsizeZone, __map_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::tree::{TreeIteratorUsizeZone, TreeNodeUsizeZone};
use crate::lib::utility::{make_pair, swap_ref};
use crate::lib::vector::{VectorStatsScope, VectorZone};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStats {
    pub zones: VectorZone,
    pub stats: VectorStatsScope,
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
    pub unsafe fn destroy(this: *mut Self) { Self::destroy_2(this); }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).zone_name = (*other).zone_name;
        (*this).zone_stats = (*other).zone_stats;
        (*this).zone = std::ptr::null_mut::<Zone>();
        (*this).support_zone_compression = (*other).support_zone_compression;
        swap_ref::<*mut Zone>(&raw mut (*this).zone, &raw mut (*other).zone);
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone {
        if (*this).zone.is_null() {
            (*this).zone = ZoneStats::new_empty_zone((*this).zone_stats, (*this).zone_name);
        }
        (*this).zone
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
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
        VectorStatsScope::push_back_move_move(&raw mut (*(*this).zone_stats).stats, this);
        for zone in rt::values(
            VectorZone::begin(&raw mut (*(*this).zone_stats).zones).__i,
            VectorZone::end(&raw mut (*(*this).zone_stats).zones).__i,
        ) {
            let size = Zone::allocation_size(zone);
            MapUsizeZone::insert_pair::<TreeNodeUsizeZone, ()>(
                &raw mut (*this).initial_values,
                &mut make_pair::<*mut Zone, usize>(zone, size),
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        VectorStatsScope::pop_back(&raw mut (*(*this).zone_stats).stats);
        MapUsizeZone::destroy_4::<allocator<TreeNodeUsizeZone>>(&raw mut (*this).initial_values);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for StatsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StatsScope::destroy(this) }
}

impl StatsScope {
    pub unsafe fn get_max_allocated_bytes(this: *mut Self) -> usize {
        *max::<usize>(&raw const (*this).max_allocated_bytes, &Self::get_current_allocated_bytes(this))
    }

    pub unsafe fn get_current_allocated_bytes(this: *mut Self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(
            VectorZone::begin(&raw mut (*(*this).zone_stats).zones).__i,
            VectorZone::end(&raw mut (*(*this).zone_stats).zones).__i,
        ) {
            total = total.wrapping_add(Zone::allocation_size(zone));
            // Adjust for initial values.
            let it = MapUsizeZone::find(&raw mut (*this).initial_values, &raw const zone);
            if ne::<*mut Zone, usize, TreeNodeUsizeZone>(it, MapUsizeZone::end(&raw mut (*this).initial_values)) {
                total = total.wrapping_sub((*__map_iterator::<TreeIteratorUsizeZone>::arrow(&raw const it)).second);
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
        let it = MapUsizeZone::find(&raw mut (*this).initial_values, &raw const zone);
        if ne::<*mut Zone, usize, TreeNodeUsizeZone>(it, MapUsizeZone::end(&raw mut (*this).initial_values)) {
            MapUsizeZone::erase_tree_iterator::<TreeNodeUsizeZone>(&raw mut (*this).initial_values, it);
        }
    }
}

impl ZoneStats {
    pub unsafe fn construct(this: *mut Self, allocator: *mut AccountingAllocator) {
        (*this).zones = VectorZone::new();
        (*this).stats = VectorStatsScope::new();
        (*this).max_allocated_bytes = 0;
        (*this).total_deleted_bytes = 0;
        (*this).allocator = allocator;
    }

    pub unsafe fn destroy(this: *mut Self) {
        VectorStatsScope::destroy(&raw mut (*this).stats);
        VectorZone::destroy(&raw mut (*this).zones);
    }

    pub unsafe fn get_max_allocated_bytes(this: *const Self) -> usize {
        *max::<usize>(&raw const (*this).max_allocated_bytes, &Self::get_current_allocated_bytes(this))
    }

    pub unsafe fn get_current_allocated_bytes(this: *const Self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(
            VectorZone::begin_const(&raw const (*this).zones).__i,
            VectorZone::end_const(&raw const (*this).zones).__i,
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
        VectorZone::push_back(&raw mut (*this).zones, zone);
        zone
    }

    pub unsafe fn return_zone(this: *mut Self, zone: *mut Zone) {
        let current_total = Self::get_current_allocated_bytes(this);
        // Update max.
        (*this).max_allocated_bytes = (*this).max_allocated_bytes.max(current_total);
        // Update stats.
        for stat_scope in rt::values(
            VectorStatsScope::begin(&raw mut (*this).stats).__i,
            VectorStatsScope::end(&raw mut (*this).stats).__i,
        ) {
            StatsScope::zone_returned(stat_scope, zone);
        }
        // Remove from used.
        let it = find_ptr___wrap_iter_2::<*mut *mut Zone, *mut Zone, *mut Zone>(
            VectorZone::begin(&raw mut (*this).zones),
            VectorZone::end(&raw mut (*this).zones),
            &raw const zone,
        );
        VectorZone::erase_ptr___wrap_iter(&raw mut (*this).zones, __wrap_iter::<*const *mut Zone>::from_ptr(it));
        let v = Zone::allocation_size(zone);
        (*this).total_deleted_bytes = (*this).total_deleted_bytes.wrapping_add(v);
        if !zone.is_null() {
            Zone::destroy(zone);
            rt::operator_delete(zone as *mut rt::c_void);
        }
    }
}
