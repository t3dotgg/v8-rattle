// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-and-builders.h

use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAndBuilders {
    /// Prefixed with main_ to avoid naming conflicts.
    pub main_graph: *mut TFGraph,
    pub main_common: CommonOperatorBuilder,
    pub main_machine: MachineOperatorBuilder,
    pub main_simplified: SimplifiedOperatorBuilder,
}

impl GraphAndBuilders {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).main_graph = Zone::make_zone::<TFGraph>(zone, zone);
        CommonOperatorBuilder::construct(&raw mut (*this).main_common, zone);
        MachineOperatorBuilder::construct(
            &raw mut (*this).main_machine,
            zone,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        SimplifiedOperatorBuilder::construct(&raw mut (*this).main_simplified, zone);
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).main_graph }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).main_common }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).main_machine }
}
