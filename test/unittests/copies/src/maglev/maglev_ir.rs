// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-ir.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_16, BitField};
use crate::src::maglev::maglev_ir::{Float64Constant, NodeBase, OpProperties, Opcode, ValueNode};
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

impl NodeBase {
    /// Inputs must be initialized manually.
    #[inline]
    pub unsafe fn make_usize_float64_constant(
        zone: Ptr<Zone>,
        input_count: usize,
        args: Ptr<f64>,
    ) -> Ptr<Float64Constant> {
        let node = Self::allocate_float64_constant(zone, input_count, args);
        node
    }

    #[inline]
    pub unsafe fn allocate_float64_constant(
        zone: Ptr<Zone>,
        input_count: usize,
        args: Ptr<f64>,
    ) -> Ptr<Float64Constant> {
        let size_before_inputs: usize = 0;
        sbxcheck_le!(input_count);
        let size_before_node = size_before_inputs.wrapping_add(input_count.wrapping_mul(size_of::<Ptr<ValueNode>>()));
        // DCHECK(is_aligned(size_before_node, alignof(Derived)));
        let size = size_before_node.wrapping_add(size_of::<Float64Constant>());
        let raw_buffer = zone.allocate(size).raw() as usize as isize;
        let node_buffer = Ptr::new((raw_buffer as usize).wrapping_add(size_before_node) as *mut rt::c_void);
        let bitfield = BitField::<Opcode, 0, 16, usize>::encode(Self::OPCODE_OF_FLOAT64_CONSTANT)
            | BitField::<OpProperties, 32, 16, usize>::encode(Float64Constant::PROPERTIES)
            | BitField::<usize, 16, 16, usize>::encode::<
                { BitField::<usize, 16, 16, usize>::MAX },
                { BIT_FIELD_SHIFT_16 },
            >(input_count);
        let node =
            rt::new_at(node_buffer.cast::<Float64Constant>(), Float64Constant::new(bitfield, rt::f64_to_usize(*args)));
        node
    }
}
