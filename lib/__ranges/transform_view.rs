// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/transform_view.h

use crate::lib::__ranges::access::{begin, end};
use crate::lib::__ranges::iota_view::{iota_view_i32_i32, iota_view_i32_i32___iterator, op_eq};
use crate::lib::__ranges::movable_box::{
    ranges___movable_box_Lambda_03e39, ranges___movable_box_Lambda_20061, ranges___movable_box_Lambda_2265e,
    ranges___movable_box_Lambda_27e4f, ranges___movable_box_Lambda_4a4c7, ranges___movable_box_Lambda_5f6d0,
    ranges___movable_box_Lambda_68f0c, ranges___movable_box_Lambda_7abea, ranges___movable_box_Lambda_a7e33,
    ranges___movable_box_Lambda_c255e, ranges___movable_box_Lambda_d38e6, ranges___movable_box_Lambda_d8c32,
    ranges___movable_box_Lambda_ddf19, ranges___movable_box_Lambda_ffa55,
};
use crate::lib::__utility::in_place::in_place;
use crate::src::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_1ca6a, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_3a7cc,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_5f798, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_8c633,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_93ac3, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_98fe0,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_99edc, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_acd52,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_adb78, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_b93e1,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ba51c, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_cab9e,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_edaaa, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_fd934,
};
use crate::src::maglev::maglev_ir::{
    CallBuiltin_stack_args_Lambda, CallWithSpread_args_no_spread_Lambda, ConstInput,
    ConstructWithSpread_args_no_spread_Lambda, Input, NodeBase_inputs_Lambda_2206, NodeBase_inputs_Lambda_2212,
    VarargsNodeTMixin_1_260e_args_from_to_Lambda, VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
    VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    VarargsNodeTMixin_2_dc14_args_from_to_Lambda, VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
    VarargsNodeTMixin_3_5bfd_args_from_to_Lambda, VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
    VarargsNodeTMixin_4_a083_args_from_to_Lambda, VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_7571d {
    pub __func_: ranges___movable_box_Lambda_ffa55,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_9a615 {
    pub __func_: ranges___movable_box_Lambda_d38e6,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_5fc42 {
    pub __func_: ranges___movable_box_Lambda_c255e,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_c584e {
    pub __func_: ranges___movable_box_Lambda_5f6d0,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef {
    pub __func_: ranges___movable_box_Lambda_20061,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_36afc {
    pub __func_: ranges___movable_box_Lambda_ddf19,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_0f59d {
    pub __func_: ranges___movable_box_Lambda_d8c32,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_f3d51 {
    pub __func_: ranges___movable_box_Lambda_27e4f,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e {
    pub __func_: ranges___movable_box_Lambda_2265e,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_c552a {
    pub __func_: ranges___movable_box_Lambda_4a4c7,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_7d220 {
    pub __func_: ranges___movable_box_Lambda_7abea,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_7688c {
    pub __func_: ranges___movable_box_Lambda_68f0c,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_fa815 {
    pub __func_: ranges___movable_box_Lambda_a7e33,
    pub __base_: iota_view_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda_6f327 {
    pub __func_: ranges___movable_box_Lambda_03e39,
    pub __base_: iota_view_i32_i32,
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7571d {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: CallBuiltin_stack_args_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_ffa55::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_9a615 {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: CallWithSpread_args_no_spread_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_d38e6::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_5fc42 {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: ConstructWithSpread_args_no_spread_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_c255e::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_c584e {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: NodeBase_inputs_Lambda_2206) -> Self {
        Self { __func_: ranges___movable_box_Lambda_5f6d0::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: NodeBase_inputs_Lambda_2212) -> Self {
        Self { __func_: ranges___movable_box_Lambda_20061::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_36afc {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_4_b56e_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_ddf19::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7d220 {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_3_35b0_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_7abea::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_c552a {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_4_3d54_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_4a4c7::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_1_8cf1_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_2265e::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_0f59d {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_1_260e_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_d8c32::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_f3d51 {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_3_5bfd_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_27e4f::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7688c {
    #[inline]
    pub unsafe fn new(
        __base: iota_view_i32_i32,
        mut __func: VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    ) -> Self {
        Self { __func_: ranges___movable_box_Lambda_68f0c::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_fa815 {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_4_a083_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_a7e33::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_6f327 {
    #[inline]
    pub unsafe fn new(__base: iota_view_i32_i32, mut __func: VarargsNodeTMixin_2_dc14_args_from_to_Lambda) -> Self {
        Self { __func_: ranges___movable_box_Lambda_03e39::new_Lambda(in_place, &raw mut __func), __base_: __base }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7571d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_9a615 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_5fc42 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_c584e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_36afc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7688c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_0f59d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7d220 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_f3d51 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_6f327 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_fa815 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_c552a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867::new(
            this,
            begin.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7571d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_9a615 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_5fc42 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_c584e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_36afc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7688c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_0f59d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_7d220 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_f3d51 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_6f327 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_fa815 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda_c552a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867::new(
            this,
            end.call_iota_view_i32_i32_ref((*this).__base_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7571d,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_9a615,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_5fc42,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_c584e,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_36afc,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7688c,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_0f59d,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_f3d51,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_6f327,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_fa815,
    pub __current_: iota_view_i32_i32___iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 {
    pub __parent_: *mut ranges_transform_view_iota_view_i32_i32_Lambda_c552a,
    pub __current_: iota_view_i32_i32___iterator,
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7571d,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_9a615,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_5fc42,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_c584e,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_36afc,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7688c,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_0f59d,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_f3d51,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_6f327,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_fa815,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 {
    #[inline]
    pub unsafe fn new(
        __parent: *mut ranges_transform_view_iota_view_i32_i32_Lambda_c552a,
        __current: iota_view_i32_i32___iterator,
    ) -> Self {
        Self { __parent_: __parent, __current_: __current }
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_98fe0(
            ranges___movable_box_Lambda_ffa55::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_b93e1(
            ranges___movable_box_Lambda_d38e6::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_1ca6a(
            ranges___movable_box_Lambda_c255e::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_cab9e(
            ranges___movable_box_Lambda_5f6d0::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883 {
    #[inline]
    pub unsafe fn op_deref(self) -> ConstInput {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ba51c(
            ranges___movable_box_Lambda_20061::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_93ac3(
            ranges___movable_box_Lambda_27e4f::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_edaaa(
            ranges___movable_box_Lambda_7abea::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_fd934(
            ranges___movable_box_Lambda_2265e::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_99edc(
            ranges___movable_box_Lambda_03e39::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_adb78(
            ranges___movable_box_Lambda_a7e33::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_5f798(
            ranges___movable_box_Lambda_d8c32::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_3a7cc(
            ranges___movable_box_Lambda_68f0c::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_acd52(
            ranges___movable_box_Lambda_4a4c7::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_8c633(
            ranges___movable_box_Lambda_ddf19::op_deref(&raw mut (*self.__parent_).__func_),
            self.__current_.op_deref(),
        )
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

impl ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        iota_view_i32_i32___iterator::op_dec(&raw mut (*this).__current_);
        this
    }
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_b9e51(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_66558(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_9a7d9(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_f2d6c(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_8aa53(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_afdb8(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_a86ac(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_a6d27(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_166de,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_ae39b(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_787f6(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_16395(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_89eac(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_4c883,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[inline]
pub unsafe fn ranges_op_eq___iterator_0_ref___iterator_0_ref_b66ee(
    __x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
    __y: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
) -> bool {
    op_eq(__x.__current_, __y.__current_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_de04c(
        self,
        __range: iota_view_i32_i32,
        __f: *mut CallBuiltin_stack_args_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_7571d {
        ranges_transform_view_iota_view_i32_i32_Lambda_7571d::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_3b321(
        self,
        __range: iota_view_i32_i32,
        __f: *mut CallWithSpread_args_no_spread_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_9a615 {
        ranges_transform_view_iota_view_i32_i32_Lambda_9a615::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_21b22(
        self,
        __range: iota_view_i32_i32,
        __f: *mut ConstructWithSpread_args_no_spread_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_5fc42 {
        ranges_transform_view_iota_view_i32_i32_Lambda_5fc42::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_2396c(
        self,
        __range: iota_view_i32_i32,
        __f: *mut NodeBase_inputs_Lambda_2206,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_c584e {
        ranges_transform_view_iota_view_i32_i32_Lambda_c584e::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_86261(
        self,
        __range: iota_view_i32_i32,
        __f: *mut NodeBase_inputs_Lambda_2212,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef {
        ranges_transform_view_iota_view_i32_i32_Lambda_0a9ef::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_26012(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_36afc {
        ranges_transform_view_iota_view_i32_i32_Lambda_36afc::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_f9d99(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_7d220 {
        ranges_transform_view_iota_view_i32_i32_Lambda_7d220::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_2f1d4(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_c552a {
        ranges_transform_view_iota_view_i32_i32_Lambda_c552a::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_9a8e3(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e {
        ranges_transform_view_iota_view_i32_i32_Lambda_e8d4e::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_9c41f(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_1_260e_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_0f59d {
        ranges_transform_view_iota_view_i32_i32_Lambda_0f59d::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_eb282(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_3_5bfd_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_f3d51 {
        ranges_transform_view_iota_view_i32_i32_Lambda_f3d51::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_8e7bf(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_7688c {
        ranges_transform_view_iota_view_i32_i32_Lambda_7688c::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_3fdbd(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_4_a083_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_fa815 {
        ranges_transform_view_iota_view_i32_i32_Lambda_fa815::new(__range, *__f)
    }

    #[inline]
    pub unsafe fn __transform_call_iota_view_i32_i32_Lambda_iota_view_i32_i32_ref_Lambda_ref_const_406_0ef76(
        self,
        __range: iota_view_i32_i32,
        __f: *mut VarargsNodeTMixin_2_dc14_args_from_to_Lambda,
    ) -> ranges_transform_view_iota_view_i32_i32_Lambda_6f327 {
        ranges_transform_view_iota_view_i32_i32_Lambda_6f327::new(__range, *__f)
    }
}

pub const transform: __fn = __fn { _empty: 0 };
