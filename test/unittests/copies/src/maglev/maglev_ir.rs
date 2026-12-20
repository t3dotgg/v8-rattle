// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-ir.h

use crate::src::base::bit_field::{
    BitField_OpProperties_32_16_usize, BitField_Opcode_0_16_usize, BitField_usize_16_16_usize, base_kShift_21828,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::logging::CmpLEImpl_usize_i32;
use crate::src::maglev::maglev_ir::{Float64Constant, NodeBase, ValueNode};
use crate::src::zone::zone::Zone;

impl NodeBase {
    /// Inputs must be initialized manually.
    #[inline]
    pub unsafe fn New_Float64Constant_f64(zone: *mut Zone, input_count: usize, args: *mut f64) -> *mut Float64Constant {
        let node = Self::Allocate_Float64Constant_f64(zone, input_count, args);
        node
    }

    #[inline]
    pub unsafe fn Allocate_Float64Constant_f64(
        zone: *mut Zone,
        input_count: usize,
        args: *mut f64,
    ) -> *mut Float64Constant {
        let size_before_inputs: usize = 0;
        let _cmp = CmpLEImpl_usize_i32(input_count, Self::kMaxInputs);
        rt::check!(_cmp, V8_Fatal, c"input_count <= kMaxInputs");
        let size_before_node = size_before_inputs.wrapping_add(input_count.wrapping_mul(size_of::<*mut ValueNode>()));
        let size = size_before_node.wrapping_add(size_of::<Float64Constant>());
        let raw_buffer = Zone::Allocate(zone, size) as usize as isize;
        let node_buffer = (raw_buffer as usize).wrapping_add(size_before_node) as *mut rt::c_void;
        let bitfield = BitField_Opcode_0_16_usize::encode_Opcode(Self::opcode_of_Float64Constant)
            | BitField_OpProperties_32_16_usize::encode_OpProperties(Float64Constant::kProperties)
            | BitField_usize_16_16_usize::base_encode_usize_51b63::<
                { BitField_usize_16_16_usize::base_kMax_c2d23 },
                { base_kShift_21828 },
            >(input_count);
        let node =
            rt::new_at(node_buffer as *mut Float64Constant, Float64Constant::new(bitfield, rt::f64_to_usize(*args)));
        node
    }
}
