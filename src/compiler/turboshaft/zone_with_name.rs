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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName {
    /// NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope: ZoneStatsScope,
}

impl ZoneWithName {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneStatsScope::destroy(&raw mut (*this).scope); }

    #[inline]
    // DCHECK_EQ(std::strcmp(name, Name.c_str()), 0);
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope: ZoneStatsScope::new(pool, name, support_zone_compression) }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStatsScope::zone(&raw mut (*this).scope) }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn to_zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }

    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Zone { Self::get(this) }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        ZoneStatsScope::construct_move(&raw mut (*this).scope, &raw mut (*other).scope);
    }

    #[inline]
    pub unsafe fn make_node_origin_table(this: *mut Self, args: *mut Self) -> *mut NodeOriginTable {
        Zone::make_zone::<NodeOriginTable>(Self::get(this), Self::to_zone_ptr(args))
    }

    #[inline]
    pub unsafe fn make_graph(this: *mut Self, args: *mut Self, args_2: *mut GraphOrigin) -> *mut Graph {
        Zone::make_graph_zone(Self::get(this), Self::to_zone_ptr(args), *args_2, 2048)
    }

    #[inline]
    pub unsafe fn make_frame(this: *mut Self, args: *mut i32, args_2: *mut Self) -> *mut Frame {
        Zone::make_frame(Self::get(this), *args, Self::to_zone_ptr(args_2))
    }

    #[inline]
    pub unsafe fn make_instruction_sequence(
        this: *mut Self,
        args: *mut *mut Isolate,
        args_2: *mut Self,
        args_3: *mut *mut InstructionBlocks,
    ) -> *mut InstructionSequence {
        Zone::make_instruction_sequence(Self::get(this), *args, Self::to_zone_ptr(args_2), *args_3)
    }

    #[inline]
    pub unsafe fn make_register_allocation_data(
        this: *mut Self,
        args: *mut *const RegisterConfiguration,
        args_2: *mut Self,
        args_3: *mut *mut Frame,
        args_4: *mut *mut InstructionSequence,
        args_5: *mut *mut TickCounter,
        args_6: *mut *mut i8,
    ) -> *mut RegisterAllocationData {
        Zone::make_register_allocation_data(
            Self::get(this),
            *args,
            Self::to_zone_ptr(args_2),
            *args_3,
            *args_4,
            *args_5,
            *args_6,
        )
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) { ZoneStatsScope::dispose(&raw mut (*this).scope); }
}

impl rt::Destroy for ZoneWithName {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName) { ZoneWithName::destroy(this) }
}
