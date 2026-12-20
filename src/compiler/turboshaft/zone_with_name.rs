// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/zone-with-name.h

use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::backend::instruction::{InstructionBlock, InstructionSequence};
use crate::src::compiler::backend::register_allocator::RegisterAllocationData;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_Origin};
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStats_Scope};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName {
    /// NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName) { ZoneWithName::dtor(this) }
}

impl ZoneWithName {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }

    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Zone { Self::get(this) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        ZoneStats_Scope::ctor(&raw mut (*this).scope_, &raw mut (*other).scope_);
    }

    #[inline]
    pub unsafe fn New_NodeOriginTable_10bd(this: *mut Self, args: *mut Self) -> *mut NodeOriginTable {
        Zone::New_NodeOriginTable(Self::get(this), Self::to_Zone_ptr(args))
    }

    #[inline]
    pub unsafe fn New_Graph_eed3(this: *mut Self, args: *mut Self, args_2: *mut Graph_Origin) -> *mut Graph {
        Zone::New_Graph_Zone_ptr(Self::get(this), Self::to_Zone_ptr(args), *args_2, 2048)
    }

    #[inline]
    pub unsafe fn New_Frame_i32_ref_cdf9(this: *mut Self, args: *mut i32, args_2: *mut Self) -> *mut Frame {
        Zone::New_Frame(Self::get(this), *args, Self::to_Zone_ptr(args_2))
    }

    #[inline]
    pub unsafe fn New_a9bc(
        this: *mut Self,
        args: *mut *mut Isolate,
        args_2: *mut Self,
        args_3: *mut *mut ZoneVector<*mut InstructionBlock>,
    ) -> *mut InstructionSequence {
        Zone::New_InstructionSequence(Self::get(this), *args, Self::to_Zone_ptr(args_2), *args_3)
    }

    #[inline]
    pub unsafe fn New_ec68(
        this: *mut Self,
        args: *mut *const RegisterConfiguration,
        args_2: *mut Self,
        args_3: *mut *mut Frame,
        args_4: *mut *mut InstructionSequence,
        args_5: *mut *mut TickCounter,
        args_6: *mut *mut i8,
    ) -> *mut RegisterAllocationData {
        Zone::New_RegisterAllocationData(
            Self::get(this),
            *args,
            Self::to_Zone_ptr(args_2),
            *args_3,
            *args_4,
            *args_5,
            *args_6,
        )
    }

    #[inline]
    pub unsafe fn Destroy(this: *mut Self) { ZoneStats_Scope::Destroy(&raw mut (*this).scope_); }
}
