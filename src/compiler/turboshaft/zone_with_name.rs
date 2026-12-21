// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/zone-with-name.h

use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::register_allocator::RegisterAllocationData;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin};
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStatsScope};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::InstructionBlocks;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName {
    /// NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope: ZoneStatsScope,
}

impl ZoneWithName {
    #[inline]
    pub unsafe fn destroy(&self) { self.scope.destroy(); }

    #[inline]
    // DCHECK_EQ(std::strcmp(name, Name.c_str()), 0);
    pub unsafe fn new(pool: Ptr<ZoneStats>, name: Ptr<i8>, support_zone_compression: bool) -> Self {
        Self { scope: ZoneStatsScope::new(pool, name, support_zone_compression) }
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<Zone> { self.scope.zone() }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn to_zone_ptr(&self) -> Ptr<Zone> { self.get() }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Zone> { self.get() }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.scope.construct_move(other.scope.p()); }

    #[inline]
    pub unsafe fn make_node_origin_table(&self, args: Ptr<Self>) -> Ptr<NodeOriginTable> {
        self.get().make_node_origin_table_zone(args.to_zone_ptr())
    }

    #[inline]
    pub unsafe fn make_graph(&self, args: Ptr<Self>, args_2: Ptr<GraphOrigin>) -> Ptr<Graph> {
        self.get().make_graph_zone(args.to_zone_ptr(), *args_2, 2048)
    }

    #[inline]
    pub unsafe fn make_frame(&self, args: Ptr<i32>, args_2: Ptr<Self>) -> Ptr<Frame> {
        self.get().make_frame(*args, args_2.to_zone_ptr())
    }

    #[inline]
    pub unsafe fn make_instruction_sequence(
        &self,
        args: Ptr<Ptr<Isolate>>,
        args_2: Ptr<Self>,
        args_3: Ptr<Ptr<InstructionBlocks>>,
    ) -> Ptr<InstructionSequence> {
        self.get().make_instruction_sequence(*args, args_2.to_zone_ptr(), *args_3)
    }

    #[inline]
    pub unsafe fn make_register_allocation_data(
        &self,
        args: Ptr<Ptr<RegisterConfiguration>>,
        args_2: Ptr<Self>,
        args_3: Ptr<Ptr<Frame>>,
        args_4: Ptr<Ptr<InstructionSequence>>,
        args_5: Ptr<Ptr<TickCounter>>,
        args_6: Ptr<Ptr<i8>>,
    ) -> Ptr<RegisterAllocationData> {
        self.get().make_register_allocation_data(*args, args_2.to_zone_ptr(), *args_3, *args_4, *args_5, *args_6)
    }

    #[inline]
    pub unsafe fn dispose(&self) { self.scope.dispose(); }
}

impl rt::Destroy for ZoneWithName {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName) { ZoneWithName::destroy(&*this) }
}
