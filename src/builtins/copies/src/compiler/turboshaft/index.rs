// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::src::compiler::turboshaft::index::{V, turboshaft_rep_f4c3a};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::smi::Smi;

impl V<BytecodeArray> {
    pub const turboshaft_rep_e6107: RegisterRepresentation = turboshaft_rep_f4c3a;
}

pub static V_Smi_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Smi>::turboshaft_rep_a176c);
