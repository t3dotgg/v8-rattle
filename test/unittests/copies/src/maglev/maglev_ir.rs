// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-ir.h

use crate::src::base::bit_field::BitField;
use crate::src::maglev::maglev_ir::{Float64Constant, NodeBase, OpProperties, Opcode, ValueNode};
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::zone::zone::Zone;

impl NodeBase {
    #[inline]
    pub unsafe fn allocate_float64_constant_f64(
        zone: *mut Zone,
        input_count: usize,
        args: *mut f64,
    ) -> *mut Float64Constant {
        let size_before_inputs: usize = 0;
        sbxcheck_le!(input_count);
        let size_before_node = size_before_inputs + input_count.wrapping_mul(size_of::<*mut ValueNode>());
        let size = size_before_node.wrapping_add(size_of::<Float64Constant>());
        let raw_buffer = Zone::allocate(zone, size) as usize as isize;
        let node_buffer = (raw_buffer as usize).wrapping_add(size_before_node) as *mut rt::c_void;
        let bitfield = BitField::<Opcode, 0, 16, usize>::encode(Self::OPCODE_OF_FLOAT64_CONSTANT)
            | BitField::<OpProperties, 32, 16, usize>::encode(Float64Constant::PROPERTIES)
            | BitField::<usize, 16, 16, usize>::encode(input_count);
        let node =
            rt::new_at(node_buffer as *mut Float64Constant, Float64Constant::new(bitfield, rt::f64_to_usize(*args)));
        node
    }
}
