// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::src::compiler::turboshaft::index::{V, V_TRAITS_REP};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::smi::Smi;

impl V<BytecodeArray> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

pub static REP_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Smi>::REP);
