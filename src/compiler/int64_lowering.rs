// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/int64-lowering.h

use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64Lowering {
    pub _empty: u8,
}

impl Int64Lowering {
    #[inline]
    pub unsafe fn new(
        graph: Ptr<TFGraph>,
        machine: Ptr<MachineOperatorBuilder>,
        common: Ptr<CommonOperatorBuilder>,
        simplified_: Ptr<SimplifiedOperatorBuilder>,
        zone: Ptr<Zone>,
        signature: Ptr<Signature<MachineRepresentation>>,
    ) -> Self {
        Self { _empty: 0 }
    }
}
