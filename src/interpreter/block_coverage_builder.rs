// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/block-coverage-builder.h

use crate::src::ast::ast::{ConditionalChain, NaryOperation};
use crate::src::ast::ast_source_ranges::{
    ConditionalChainSourceRanges, NaryOperationSourceRanges, SourceRange, SourceRangeKind, SourceRangeMap,
};
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// Used to generate inc_block_counter bytecodes and the {source range, slot}
/// mapping for block coverage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockCoverageBuilder {
    /// Contains source range information for allocated block coverage counter
    /// slots. Slot i covers range slots[i].
    pub slots: ZoneVector<SourceRange>,
    pub builder: Ptr<BytecodeArrayBuilder>,
    pub source_range_map: Ptr<SourceRangeMap>,
}

impl BlockCoverageBuilder {
    #[inline]
    // DCHECK_NOT_NULL(builder);
    // DCHECK_NOT_NULL(source_range_map);
    pub unsafe fn new(
        zone: Ptr<Zone>,
        builder: Ptr<BytecodeArrayBuilder>,
        source_range_map: Ptr<SourceRangeMap>,
    ) -> Self {
        Self { slots: ZoneVector::with_size(0, zone), builder, source_range_map }
    }

    pub const NO_COVERAGE_ARRAY_SLOT: i32 = -1;

    #[inline]
    pub unsafe fn allocate_block_coverage_slot(&self, node: Ptr<ZoneObject>, kind: SourceRangeKind) -> i32 {
        let ranges = self.source_range_map.find(node);
        if ranges.is_null() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let mut range = ranges.get_range(kind);
        if range.is_empty() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let slot = self.slots.size() as i32;
        self.slots.emplace_back(range.p());
        slot
    }

    #[inline]
    pub unsafe fn allocate_nary_block_coverage_slot(&self, node: Ptr<NaryOperation>, index: usize) -> i32 {
        let ranges = self.source_range_map.find(node.cast()).cast::<NaryOperationSourceRanges>();
        if ranges.is_null() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let mut range = ranges.get_range_at_index(index);
        if range.is_empty() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let slot = self.slots.size() as i32;
        self.slots.emplace_back(range.p());
        slot
    }

    #[inline]
    pub unsafe fn allocate_conditional_chain_block_coverage_slot(
        &self,
        node: Ptr<ConditionalChain>,
        kind: SourceRangeKind,
        index: usize,
    ) -> i32 {
        let ranges = self.source_range_map.find(node.cast()).cast::<ConditionalChainSourceRanges>();
        if ranges.is_null() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let mut range = ranges.get_range_at_index(kind, index);
        if range.is_empty() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let slot = self.slots.size() as i32;
        self.slots.emplace_back(range.p());
        slot
    }

    #[inline]
    pub unsafe fn increment_block_counter(&self, coverage_array_slot: i32) {
        if coverage_array_slot == Self::NO_COVERAGE_ARRAY_SLOT {
            return;
        }
        self.builder.inc_block_counter(coverage_array_slot);
    }

    #[inline]
    pub unsafe fn increment_block_counter_zone_object(&self, node: Ptr<ZoneObject>, kind: SourceRangeKind) {
        let slot = self.allocate_block_coverage_slot(node, kind);
        self.increment_block_counter(slot);
    }

    #[inline]
    pub unsafe fn slots(&self) -> Ptr<ZoneVector<SourceRange>> { self.slots.p() }
}
