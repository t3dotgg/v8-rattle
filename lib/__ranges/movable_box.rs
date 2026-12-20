// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/movable_box.h

use crate::lib::__utility::in_place::in_place_t;
use crate::src::maglev::maglev_ir::{
    CallBuiltin_stack_args_Lambda, CallWithSpread_args_no_spread_Lambda, ConstructWithSpread_args_no_spread_Lambda,
    NodeBase_inputs_Lambda_2206, NodeBase_inputs_Lambda_2212, VarargsNodeTMixin_1_260e_args_from_to_Lambda,
    VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
    VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    VarargsNodeTMixin_2_dc14_args_from_to_Lambda, VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
    VarargsNodeTMixin_3_5bfd_args_from_to_Lambda, VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
    VarargsNodeTMixin_4_a083_args_from_to_Lambda, VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_afd7f {
    pub __val_: CallBuiltin_stack_args_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_6182d {
    pub __val_: CallWithSpread_args_no_spread_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_9485c {
    pub __val_: ConstructWithSpread_args_no_spread_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_528c7 {
    pub __val_: NodeBase_inputs_Lambda_2206,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_1f914 {
    pub __val_: NodeBase_inputs_Lambda_2212,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_3bf72 {
    pub __val_: VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_d10a0 {
    pub __val_: VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_3a411 {
    pub __val_: VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_942c9 {
    pub __val_: VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_0f518 {
    pub __val_: VarargsNodeTMixin_1_260e_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_11a25 {
    pub __val_: VarargsNodeTMixin_3_5bfd_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_d5ebd {
    pub __val_: VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_2cb8c {
    pub __val_: VarargsNodeTMixin_4_a083_args_from_to_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_holder_Lambda_8694a {
    pub __val_: VarargsNodeTMixin_2_dc14_args_from_to_Lambda,
}

impl ranges___movable_box_holder_Lambda_afd7f {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut CallBuiltin_stack_args_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_6182d {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut CallWithSpread_args_no_spread_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_9485c {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut ConstructWithSpread_args_no_spread_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_528c7 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut NodeBase_inputs_Lambda_2206) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_1f914 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut NodeBase_inputs_Lambda_2212) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_3bf72 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_4_b56e_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_d10a0 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_3_35b0_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_3a411 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_4_3d54_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_942c9 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_1_8cf1_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_0f518 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_1_260e_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_11a25 {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_3_5bfd_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_d5ebd {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: in_place_t,
        __args: *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    ) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_2cb8c {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_4_a083_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

impl ranges___movable_box_holder_Lambda_8694a {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, __args: *mut VarargsNodeTMixin_2_dc14_args_from_to_Lambda) -> Self {
        Self { __val_: *__args }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_ffa55 {
    pub __holder_: ranges___movable_box_holder_Lambda_afd7f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_d38e6 {
    pub __holder_: ranges___movable_box_holder_Lambda_6182d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_c255e {
    pub __holder_: ranges___movable_box_holder_Lambda_9485c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_5f6d0 {
    pub __holder_: ranges___movable_box_holder_Lambda_528c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_20061 {
    pub __holder_: ranges___movable_box_holder_Lambda_1f914,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_27e4f {
    pub __holder_: ranges___movable_box_holder_Lambda_11a25,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_a7e33 {
    pub __holder_: ranges___movable_box_holder_Lambda_2cb8c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_4a4c7 {
    pub __holder_: ranges___movable_box_holder_Lambda_3a411,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_2265e {
    pub __holder_: ranges___movable_box_holder_Lambda_942c9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_03e39 {
    pub __holder_: ranges___movable_box_holder_Lambda_8694a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_d8c32 {
    pub __holder_: ranges___movable_box_holder_Lambda_0f518,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_68f0c {
    pub __holder_: ranges___movable_box_holder_Lambda_d5ebd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_7abea {
    pub __holder_: ranges___movable_box_holder_Lambda_d10a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges___movable_box_Lambda_ddf19 {
    pub __holder_: ranges___movable_box_holder_Lambda_3bf72,
}

impl ranges___movable_box_Lambda_ffa55 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut CallBuiltin_stack_args_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_afd7f::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_d38e6 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut CallWithSpread_args_no_spread_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_6182d::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_c255e {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut ConstructWithSpread_args_no_spread_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_9485c::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_5f6d0 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut NodeBase_inputs_Lambda_2206) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_528c7::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_20061 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut NodeBase_inputs_Lambda_2212) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_1f914::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_ddf19 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_4_b56e_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_3bf72::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_7abea {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_3_35b0_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_d10a0::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_4a4c7 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_4_3d54_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_3a411::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_2265e {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_1_8cf1_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_942c9::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_d8c32 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_1_260e_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_0f518::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_27e4f {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_3_5bfd_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_11a25::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_68f0c {
    #[inline]
    pub unsafe fn new_Lambda(
        __inplace: in_place_t,
        __args: *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    ) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_d5ebd::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_a7e33 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_4_a083_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_2cb8c::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_03e39 {
    #[inline]
    pub unsafe fn new_Lambda(__inplace: in_place_t, __args: *mut VarargsNodeTMixin_2_dc14_args_from_to_Lambda) -> Self {
        Self { __holder_: ranges___movable_box_holder_Lambda_8694a::new_Lambda(__inplace, __args) }
    }
}

impl ranges___movable_box_Lambda_ffa55 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut CallBuiltin_stack_args_Lambda { &raw mut (*this).__holder_.__val_ }
}

impl ranges___movable_box_Lambda_d38e6 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut CallWithSpread_args_no_spread_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_c255e {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut ConstructWithSpread_args_no_spread_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_5f6d0 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut NodeBase_inputs_Lambda_2206 { &raw mut (*this).__holder_.__val_ }
}

impl ranges___movable_box_Lambda_20061 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut NodeBase_inputs_Lambda_2212 { &raw mut (*this).__holder_.__val_ }
}

impl ranges___movable_box_Lambda_ddf19 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_4_b56e_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_d8c32 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_1_260e_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_27e4f {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_3_5bfd_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_2265e {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_1_8cf1_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_4a4c7 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_4_3d54_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_7abea {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_3_35b0_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_68f0c {
    #[inline]
    pub unsafe fn op_deref(
        this: *mut Self,
    ) -> *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_a7e33 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_4_a083_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}

impl ranges___movable_box_Lambda_03e39 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut VarargsNodeTMixin_2_dc14_args_from_to_Lambda {
        &raw mut (*this).__holder_.__val_
    }
}
