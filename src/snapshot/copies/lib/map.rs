// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::__functional::operations::less;
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_string,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::tuple::forward_as_tuple;
use crate::src::builtins::copies::lib::__memory::pointer_traits::__static_fancy_pointer_cast_0c50;
use crate::src::builtins::copies::lib::__tree::{
    __tree_dd3b, __tree_iterator_988f, __tree_node___value_type_string_i32_void_ptr,
};
use crate::src::builtins::copies::lib::__utility::pair::pair_a98b;
use crate::src::builtins::copies::lib::map::{__map_iterator_c531, __map_value_compare_string_e15c, map_string_i32};
use crate::src::copies::lib::__functional::operations::less_u32;
use crate::src::copies::lib::__memory::pointer_traits::pointer_traits_pair_const_string_i32_ptr;
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string, __lazy_synth_three_way_comparator_less_u32_u32,
};
use crate::src::copies::lib::__utility::pair::{pair_const_i8_ptr_i32, pair_const_string_i32};
use crate::src::copies::lib::tuple::forward_as_tuple_u32_ref;
use crate::src::snapshot::copies::lib::__memory::pointer_traits::pointer_traits_27dd;
use crate::src::snapshot::copies::lib::__tree::{
    __tree_5083, __tree_const_iterator_e7b7, __tree_iterator_d758, op_ne___tree_const_iterator_e7b7_ref,
};
use crate::src::snapshot::copies::lib::__utility::pair::pair_const_u32_list_RootIndex;
use crate::src::snapshot::copies::lib::list::list_RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_477f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_99f2 {
    pub _empty: u8,
}

impl __map_value_compare_u32_99f2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_477f {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_99f2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1d11 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

impl __lazy_synth_three_way_comparator_1d11 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_e15c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_e15c::key_comp(__comp),
            ),
        }
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_const_string_i32,
        __rhs: *const pair_const_string_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b798 {
    pub __comp_: __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7deb {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

impl __lazy_synth_three_way_comparator_b798 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_e15c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_const_i8_ptr_string::new(
                *__map_value_compare_string_e15c::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7deb {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_99f2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_99f2::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_b798 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const i8,
        __rhs: *const pair_const_string_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_const_i8_ptr_string::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_7deb {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: u32,
        __rhs: *const pair_const_u32_list_RootIndex,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __map_iterator_c531 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_i32 {
        pointer_traits_pair_const_string_i32_ptr::pointer_to(__tree_iterator_988f::op_deref(&raw const (*this).__i_))
    }
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_c531, __y: __map_iterator_c531) -> bool {
    crate::src::snapshot::copies::lib::__tree::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_c531, __y: __map_iterator_c531) -> bool {
    crate::src::snapshot::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_fd23 {
    pub __i_: __tree_const_iterator_e7b7,
}

impl __map_const_iterator_fd23 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_e7b7) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_u32_list_RootIndex {
        __tree_const_iterator_e7b7::op_deref(&raw const (*this).__i_)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u32_list_RootIndex {
        pointer_traits_27dd::pointer_to(__tree_const_iterator_e7b7::op_deref(&raw const (*this).__i_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_e7b7::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_fd23_ref(
    __x: __map_const_iterator_fd23,
    __y: __map_const_iterator_fd23,
) -> bool {
    op_ne___tree_const_iterator_e7b7_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_list_RootIndex {
    pub __tree_: __tree_5083,
}

impl map_u32_list_RootIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_5083::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_477f::new(rt::zeroed!(less_u32)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5083::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_fd23 {
        __map_const_iterator_fd23::new(__tree_5083::begin(&raw const (*this).__tree_))
    }
}

impl map_string_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_c531 {
        __map_iterator_c531::new(__tree_dd3b::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_list_RootIndex {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_fd23 {
        __map_const_iterator_fd23::new(__tree_5083::end(&raw const (*this).__tree_))
    }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator_fd23 { Self::begin(this) }
}

impl map_string_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_dd3b::size(&raw const (*this).__tree_) }

    #[inline]
    pub unsafe fn at_i8_ptr_ref_0(this: *mut Self, __arg: *mut *const i8) -> *mut i32 {
        let mut parts = __tree_dd3b::__find_equal_const_i8_ptr(&raw mut (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__tree_node___value_type_string_i32_void_ptr::__get_value(__static_fancy_pointer_cast_0c50(*child)))
            .second
    }

    #[inline]
    pub unsafe fn emplace_i8_ptr_ref_i32(this: *mut Self, __args: *mut *const i8, __args_2: *mut i32) -> pair_a98b {
        pair_a98b::new_fe4a(__tree_dd3b::__emplace_unique_i8_ptr_ref_i32(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_pair_const_i8_ptr_i32_0(this: *mut Self, __p: *mut pair_const_i8_ptr_i32) -> pair_a98b {
        pair_a98b::new_fe4a(__tree_dd3b::__emplace_unique_pair_const_i8_ptr_i32(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0(this: *mut Self, __k: *const *const i8) -> __map_iterator_c531 {
        __map_iterator_c531::new(__tree_dd3b::find_const_i8_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_list_RootIndex {
    pub unsafe fn op_index(this: *mut Self, __k: *const u32) -> *mut list_RootIndex {
        &raw mut (*__tree_iterator_d758::op_arrow(
            &__tree_5083::__emplace_unique_dc20(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
