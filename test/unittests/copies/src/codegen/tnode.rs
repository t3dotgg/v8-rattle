// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::tnode::{TNode_Int64T, TNode_IntegralT};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_SwissNameDictionary {
    pub _empty: u8,
}

impl MachineRepresentationOf_SwissNameDictionary {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

pub const PhiMachineRepresentationOf_SwissNameDictionary: MachineRepresentation =
    MachineRepresentationOf_SwissNameDictionary::value;

impl TNode_IntegralT {
    #[inline]
    pub unsafe fn new_Int64T(other: TNode_Int64T) -> Self { Self { node_: other.node_ } }
}
