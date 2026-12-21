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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAndBuilders {
    /// Prefixed with main_ to avoid naming conflicts.
    pub main_graph: Ptr<TFGraph>,
    pub main_common: CommonOperatorBuilder,
    pub main_machine: MachineOperatorBuilder,
    pub main_simplified: SimplifiedOperatorBuilder,
}

impl GraphAndBuilders {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().main_graph = zone.make_tf_graph(zone);
        self.main_common.construct(zone);
        self.main_machine.construct(
            zone,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.main_simplified.construct(zone);
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.main_graph }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.main_common.p() }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.main_machine.p() }
}
