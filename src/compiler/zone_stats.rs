// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/zone-stats.cc, src/compiler/zone-stats.h

use crate::lib::algorithm::{find_wrap_iter, max};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{MapUsizeZone, ne};
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeUsizeZone;
use crate::lib::utility::{make_pair, swap_mut};
use crate::lib::vector::vector;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStats {
    pub zones: vector<Ptr<Zone>, allocator<Ptr<Zone>>>,
    pub stats: vector<Ptr<StatsScope>, allocator<Ptr<StatsScope>>>,
    pub max_allocated_bytes: usize,
    pub total_deleted_bytes: usize,
    pub allocator: Ptr<AccountingAllocator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsScope {
    pub zone_name: Ptr<i8>,
    pub zone_stats: Ptr<ZoneStats>,
    pub zone: Ptr<Zone>,
    pub support_zone_compression: bool,
}

impl ZoneStatsScope {
    #[inline]
    pub unsafe fn new(zone_stats: Ptr<ZoneStats>, zone_name: Ptr<i8>, support_zone_compression: bool) -> Self {
        Self { zone_name, zone_stats, zone: Ptr::null(), support_zone_compression }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.dispose(); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().zone_name = other.zone_name;
        self.m().zone_stats = other.zone_stats;
        self.m().zone = Ptr::null();
        self.m().support_zone_compression = other.support_zone_compression;
        swap_mut(self.zone.p(), other.zone.p());
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> {
        if self.zone.is_null() {
            self.m().zone = self.zone_stats.new_empty_zone(self.zone_name);
        }
        self.zone
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if !self.zone.is_null() {
            self.zone_stats.return_zone(self.zone);
        }
        self.m().zone = Ptr::null();
    }
}

impl rt::Destroy for ZoneStatsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStatsScope) { ZoneStatsScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsScope {
    pub zone_stats: Ptr<ZoneStats>,
    pub initial_values: MapUsizeZone,
    pub total_allocated_bytes_at_start: usize,
    pub max_allocated_bytes: usize,
}

impl rt::Destroy for StatsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsScope) { StatsScope::destroy(&*this) }
}

impl rt::Destroy for ZoneStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStats) { ZoneStats::destroy(&*this) }
}

impl StatsScope {
    pub unsafe fn construct(&self, zone_stats: Ptr<ZoneStats>) {
        self.m().zone_stats = zone_stats;
        self.initial_values.construct();
        self.m().total_allocated_bytes_at_start = zone_stats.get_total_allocated_bytes();
        self.m().max_allocated_bytes = 0;
        self.zone_stats.stats.push_back_move(self.p());
        for zone in rt::values(self.zone_stats.zones.begin_mut().__i, self.zone_stats.zones.end_mut().__i) {
            let size = zone.allocation_size();
            self.initial_values.insert_pair_pair::<TreeNodeUsizeZone, allocator<TreeNodeUsizeZone>>(Ptr::to(
                &mut make_pair::<Ptr<Ptr<Zone>>, Ptr<usize>, _, _, Ptr<Zone>, usize>(zone, size),
            ));
            // DCHECK(res.second);
        }
    }

    pub unsafe fn destroy(&self) {
        // DCHECK_EQ(zone_stats->stats.back(), this);
        self.zone_stats.stats.pop_back();
        self.initial_values.destroy_3::<allocator<TreeNodeUsizeZone>>();
    }

    pub unsafe fn get_max_allocated_bytes(&self) -> usize {
        *max(self.max_allocated_bytes.p(), Ptr::to(&mut self.get_current_allocated_bytes()))
    }

    pub unsafe fn get_current_allocated_bytes(&self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(self.zone_stats.zones.begin_mut().__i, self.zone_stats.zones.end_mut().__i) {
            total = total.wrapping_add(zone.allocation_size());
            // Adjust for initial values.
            let it = self.initial_values.find_mut(zone.p());
            if ne(it, self.initial_values.end_mut()) {
                total = total.wrapping_sub(it.arrow().second);
            }
        }
        total
    }

    pub unsafe fn get_total_allocated_bytes(&self) -> usize {
        self.zone_stats.get_total_allocated_bytes().wrapping_sub(self.total_allocated_bytes_at_start)
    }

    pub unsafe fn zone_returned(&self, zone: Ptr<Zone>) {
        let current_total = self.get_current_allocated_bytes();
        // Update max.
        self.m().max_allocated_bytes = self.max_allocated_bytes.max(current_total);
        // Drop zone from initial value map.
        let it = self.initial_values.find_mut(zone.p());
        if ne(it, self.initial_values.end_mut()) {
            self.initial_values.erase_tree_iterator_2(it);
        }
    }
}

impl ZoneStats {
    pub unsafe fn construct(&self, allocator: Ptr<AccountingAllocator>) {
        self.m().zones = vector::<Ptr<Zone>, allocator<Ptr<Zone>>>::new();
        self.m().stats = vector::<Ptr<StatsScope>, allocator<Ptr<StatsScope>>>::new();
        self.m().max_allocated_bytes = 0;
        self.m().total_deleted_bytes = 0;
        self.m().allocator = allocator;
    }

    pub unsafe fn destroy(&self) {
        // DCHECK(zones.empty());
        // DCHECK(stats.empty());
        self.stats.destroy();
        self.zones.destroy();
    }

    pub unsafe fn get_max_allocated_bytes(&self) -> usize {
        *max(self.max_allocated_bytes.p(), Ptr::to(&mut self.get_current_allocated_bytes()))
    }

    pub unsafe fn get_current_allocated_bytes(&self) -> usize {
        let mut total: usize = 0;
        for zone in rt::values(self.zones.begin().__i, self.zones.end().__i) {
            total = total.wrapping_add(zone.allocation_size());
        }
        total
    }

    pub unsafe fn get_total_allocated_bytes(&self) -> usize {
        self.total_deleted_bytes.wrapping_add(self.get_current_allocated_bytes())
    }

    pub unsafe fn new_empty_zone(&self, zone_name: Ptr<i8>) -> Ptr<Zone> {
        let zone = rt::operator_new(size_of::<Zone>()).cast::<Zone>();
        zone.construct(self.allocator, zone_name);
        self.zones.push_back_copy(zone);
        zone
    }

    pub unsafe fn return_zone(&self, zone: Ptr<Zone>) {
        let current_total = self.get_current_allocated_bytes();
        // Update max.
        self.m().max_allocated_bytes = self.max_allocated_bytes.max(current_total);
        // Update stats.
        for stat_scope in rt::values(self.stats.begin_mut().__i, self.stats.end_mut().__i) {
            stat_scope.zone_returned(zone);
        }
        // Remove from used.
        let it = find_wrap_iter::<_, _, *mut Zone>(self.zones.begin_mut(), self.zones.end_mut(), zone.p());
        // DCHECK(it != zones.end());
        self.zones.erase_ptr(__wrap_iter::from_ptr(it));
        let v = zone.allocation_size();
        self.m().total_deleted_bytes = self.total_deleted_bytes.wrapping_add(v);
        if !zone.is_null() {
            zone.destroy();
            rt::operator_delete(zone.cast::<rt::c_void>());
        }
    }
}
