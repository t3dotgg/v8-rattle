// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::MACHINE_REPRESENTATION_OF_VALUE_2;
use rt::{Place as _, Ptr, Text as _};

pub const PHI_MACHINE_REPRESENTATION_OF: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_2;
