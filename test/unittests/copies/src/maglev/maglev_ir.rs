// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-ir.h

use crate::src::base::bit_field::{
    BitField_OpProperties_32_16_usize, BitField_Opcode_0_16_usize, BitField_usize_16_16_usize,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::logging::CmpLEImpl_usize_i32;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::maglev::maglev_ir::{Float64Constant, NodeBase, StoreMap, ValueNode};
use crate::src::zone::zone::{Zone, ZoneObject};

impl NodeBase {
    // Inputs must be initialized manually.
    #[inline]
    pub unsafe fn New_Float64Constant_f64(zone: *mut Zone, input_count: usize, args: *mut f64) -> *mut Float64Constant {
        let node = Self::Allocate_Float64Constant_f64(zone, input_count, args);
        node
    }

    #[inline]
    pub unsafe fn TryCast_StoreMap(this: *mut Self) -> *mut StoreMap {
        if Self::Is_StoreMap(this) { this as *mut StoreMap } else { std::ptr::null_mut::<StoreMap>() }
    }

    #[inline]
    pub unsafe fn Allocate_Float64Constant_f64(
        zone: *mut Zone,
        input_count: usize,
        args: *mut f64,
    ) -> *mut Float64Constant {
        let size_before_inputs: usize = 0;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_usize_i32(input_count, Self::kMaxInputs);
        rt::check!(_cmp, V8_Fatal, c"input_count <= kMaxInputs");
        let size_before_node: usize =
            size_before_inputs.wrapping_add(input_count.wrapping_mul(size_of::<*mut ValueNode>()));
        let size: usize = size_before_node.wrapping_add(size_of::<Float64Constant>());
        let raw_buffer = Zone::Allocate_NodeWithInlineInputs(zone, size) as usize as isize;
        let node_buffer = (raw_buffer as usize).wrapping_add(size_before_node) as *mut rt::c_void;
        let bitfield: usize = BitField_Opcode_0_16_usize::encode(Self::opcode_of_Float64Constant)
            | BitField_OpProperties_32_16_usize::encode(Float64Constant::kProperties)
            | BitField_usize_16_16_usize::encode(input_count);
        let node: *mut Float64Constant = rt::new_at(
            ZoneObject::op_new(size_of::<Float64Constant>(), node_buffer) as *mut Float64Constant,
            Float64Constant::new(bitfield, rt::f64_to_usize(*args)),
        );
        node
    }

    #[inline]
    pub unsafe fn Is_Construct(this: *const Self) -> bool { Self::opcode(this) == Self::opcode_of_Construct }

    #[inline]
    pub unsafe fn Is_ConstructForwardVarargs(this: *const Self) -> bool {
        Self::opcode(this) == Self::opcode_of_ConstructForwardVarargs
    }

    #[inline]
    pub unsafe fn Is_ConstructWithSpread(this: *const Self) -> bool {
        Self::opcode(this) == Self::opcode_of_ConstructWithSpread
    }

    #[inline]
    pub unsafe fn Is_StoreMap(this: *const Self) -> bool { Self::opcode(this) == Self::opcode_of_StoreMap }
}
