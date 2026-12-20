// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_b863, __static_fancy_pointer_cast_c4f8,
    pointer_traits_ee1e,
};
use crate::lib::__tree::{
    __tree_balance_after_insert___tree_node_base_void_ptr_ptr, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_next_iter_70f5, __tree_node_base_void_ptr,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_552f};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::builtins::copies::lib::__memory::allocator::allocator_ef50;
use crate::src::builtins::copies::lib::__memory::allocator_traits::allocator_traits_4d06;
use crate::src::builtins::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0c50, __static_fancy_pointer_cast_1707, __static_fancy_pointer_cast_e9d6,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::unique_ptr_039c;
use crate::src::builtins::copies::lib::__tree::{
    __tree_dd3b, __tree_iterator_988f, __tree_node___value_type_string_i32_void_ptr, __tree_node_destructor_82ed,
};
use crate::src::builtins::copies::lib::__type_traits::make_transparent::__as_transparent_string_b2d2;
use crate::src::builtins::copies::lib::__utility::pair::pair_fbf1;
use crate::src::copies::lib::__utility::pair::{pair_const_i8_ptr_i32, pair_const_string_i32};
use crate::src::copies::lib::tuple::__Cr_tuple_u32_ref_08377;
use crate::src::snapshot::copies::lib::__memory::allocator::allocator_4eb6;
use crate::src::snapshot::copies::lib::__memory::allocator_traits::allocator_traits_57e8;
use crate::src::snapshot::copies::lib::__memory::construct_at::{
    __construct_at_496b, __construct_at_67dc, __construct_at_8c3b,
};
use crate::src::snapshot::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_1276, __static_fancy_pointer_cast_489c, __static_fancy_pointer_cast_9aa6,
    __static_fancy_pointer_cast_9fe8, pointer_traits_dec0,
};
use crate::src::snapshot::copies::lib::__memory::unique_ptr::unique_ptr_abec;
use crate::src::snapshot::copies::lib::__type_traits::make_transparent::__as_transparent_u32_18fe;
use crate::src::snapshot::copies::lib::__utility::pair::{pair_702d, pair_const_u32_list_RootIndex};
use crate::src::snapshot::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_string_Lambda_577a, __try_key_extraction_string_Lambda_931e,
    __try_key_extraction_u32_Lambda_75c1,
};
use crate::src::snapshot::copies::lib::map::{
    __lazy_synth_three_way_comparator_1d11, __lazy_synth_three_way_comparator_7deb,
    __lazy_synth_three_way_comparator_b798, __map_value_compare_u32_477f,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_8a31 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_u32_list_RootIndex,
}

impl __tree_node_8a31 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_u32_list_RootIndex { &raw mut (*this).__value_ }
}

impl __tree_node___value_type_string_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor_a531(this: *mut Self, __na: allocator_ef50, __args: *const i8, __args_3: *mut i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4d06::construct_bd3e(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_1071(this: *mut Self, __na: allocator_ef50, __args: *mut pair_const_i8_ptr_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4d06::construct_4c09(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_8a31 {
    #[inline]
    pub unsafe fn ctor_cd24(
        this: *mut Self,
        __na: allocator_4eb6,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_u32_ref_08377,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_57e8::construct_7297(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_b5a7 {
    pub __na_: *mut allocator_4eb6,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_b5a7 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_4eb6, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_8a31) {
        if (*this).__value_constructed {
            allocator_traits_57e8::destroy_pair_const_u32_list_RootIndex_0(
                *(*this).__na_,
                __tree_node_8a31::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_57e8::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_d758 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_988f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_i32 {
        __tree_node___value_type_string_i32_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_d758 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_list_RootIndex {
        pointer_traits_dec0::pointer_to(__tree_node_8a31::__get_value(Self::__get_np(this)))
    }
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_988f, __y: __tree_iterator_988f) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_988f, __y: __tree_iterator_988f) -> bool { !op_eq(__x, __y) }

impl __tree_iterator_d758 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_8a31) -> Self { Self { __ptr_: __static_fancy_pointer_cast_489c(__p) } }
}

impl __tree_iterator_988f {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_d758 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_8a31 {
        __static_fancy_pointer_cast_9fe8((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_e7b7 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_e7b7 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_u32_list_RootIndex {
        __tree_node_8a31::__get_value(Self::__get_np(this))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_e7b7_ref(
    __x: __tree_const_iterator_e7b7,
    __y: __tree_const_iterator_e7b7,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_e7b7_ref(
    __x: __tree_const_iterator_e7b7,
    __y: __tree_const_iterator_e7b7,
) -> bool {
    !op_eq___tree_const_iterator_e7b7_ref(__x, __y)
}

impl __tree_const_iterator_e7b7 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_end_node___tree_node_base_void_ptr_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }

    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_8a31 {
        __static_fancy_pointer_cast_9fe8((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5083 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_5083 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }

    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }

    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_4eb6 { this as *mut allocator_4eb6 }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_5083 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_u32_477f {
        this as *mut __map_value_compare_u32_477f
    }

    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_8a31 {
        __static_fancy_pointer_cast_1276((*Self::__end_node_const(this)).__left_)
    }

    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_u32_477f) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_e7b7 {
        __tree_const_iterator_e7b7::new((*this).__begin_node_)
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_988f {
        __tree_iterator_988f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_5083 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_e7b7 {
        __tree_const_iterator_e7b7::new(Self::__end_node_const(this))
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn __emplace_unique_i8_ptr_ref_i32(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> pair_fbf1 {
        __try_key_extraction_string_Lambda_931e(
            __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1078 { this_: this },
            __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i8_ptr_i32(
        this: *mut Self,
        __args: *mut pair_const_i8_ptr_i32,
    ) -> pair_fbf1 {
        __try_key_extraction_string_Lambda_577a(
            __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1078 { this_: this },
            __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_5083 {
    #[inline]
    pub unsafe fn __emplace_unique_dc20(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_08377,
        __args_3: *mut tuple,
    ) -> pair_702d {
        __try_key_extraction_u32_Lambda_75c1(
            __tree_5083___emplace_unique_dc20_Lambda_1078 { this_: this },
            __tree_5083___emplace_unique_dc20_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1078 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1078 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5083___emplace_unique_dc20_Lambda_1078 {
    pub this_: *mut __tree_5083,
}

impl __tree_5083___emplace_unique_dc20_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_u32_ref_08377,
        __args2_4: *mut tuple,
    ) -> pair_702d {
        let mut parts = __tree_5083::__find_equal_u32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1276(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5083::__construct_node_2551((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_5083::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9aa6(unique_ptr_abec::get(&raw const h)),
            );
            r = unique_ptr_abec::release(&raw mut h);
            inserted = true;
        }
        pair_702d::new_6c89(__tree_iterator_d758::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5083___emplace_unique_dc20_Lambda_1090 {
    pub this_: *mut __tree_5083,
}

impl __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args2: *mut *const i8, __args2_2: *mut i32) -> pair_fbf1 {
        let mut h = __tree_dd3b::__construct_node_i8_ptr_ref_i32((*this).this_, __args2, __args2_2);
        let ___h = rt::guard(&raw mut h);
        let mut parts = __tree_dd3b::__find_equal_pair_const_string_i32(
            (*this).this_,
            __tree_node___value_type_string_i32_void_ptr::__get_value(unique_ptr_039c::op_arrow(&raw const h)),
        );
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0c50(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1707(unique_ptr_039c::get(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair_fbf1::new_64f0(__tree_iterator_988f::new(r), inserted)
    }
}

impl __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args2: *mut pair_const_i8_ptr_i32) -> pair_fbf1 {
        let mut h = __tree_dd3b::__construct_node_pair_const_i8_ptr_i32((*this).this_, __args2);
        let ___h = rt::guard(&raw mut h);
        let mut parts = __tree_dd3b::__find_equal_pair_const_string_i32(
            (*this).this_,
            __tree_node___value_type_string_i32_void_ptr::__get_value(unique_ptr_039c::op_arrow(&raw const h)),
        );
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0c50(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1707(unique_ptr_039c::get(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair_fbf1::new_64f0(__tree_iterator_988f::new(r), inserted)
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn find_const_i8_ptr(this: *mut Self, __key: *const *const i8) -> __tree_iterator_988f {
        let mut parts = Self::__find_equal_const_i8_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_988f::new(__static_fancy_pointer_cast_0c50(*match_))
    }
}

impl __tree_5083 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_8a31) {
        __tree_5083___tree_deleter::call(&mut __tree_5083___tree_deleter::new(this as *mut allocator_4eb6), __nd);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5083___tree_deleter {
    pub __alloc_: *mut allocator_4eb6,
}

impl __tree_5083___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_4eb6) -> Self { Self { __alloc_: __alloc } }

    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_8a31) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1276((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_57e8::destroy_pair_const_u32_list_RootIndex_0(
            *(*this).__alloc_,
            __tree_node_8a31::__get_value(__ptr),
        );
        allocator_traits_57e8::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_1276(right));
    }
}

impl __tree_dd3b {
    pub unsafe fn __find_equal_const_i8_ptr(this: *mut Self, __v: *const *const i8) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_b2d2(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_b798::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_b798::call(
                &raw const comp,
                *__v,
                __tree_node___value_type_string_i32_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0c50((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0c50((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_pair_const_string_i32(this: *mut Self, __v: *const pair_const_string_i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_b2d2(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_1d11::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_1d11::call(
                &raw const comp,
                __v,
                __tree_node___value_type_string_i32_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0c50((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0c50((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), node_ptr);
            }
        }
    }
}

impl __tree_5083 {
    pub unsafe fn __find_equal_u32(this: *mut Self, __v: *const u32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_u32_18fe(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_7deb::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_7deb::call(&raw const comp, *__v, __tree_node_8a31::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_489c(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_1276((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_489c(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_1276((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_489c(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_dd3b {
    pub unsafe fn __construct_node_i8_ptr_ref_i32(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> unique_ptr_039c {
        let na: *mut allocator_ef50 = Self::__node_alloc(this);
        let mut h = unique_ptr_039c::new_35ac(
            allocator_traits_4d06::allocate(na, 1),
            __tree_node_destructor_82ed::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_496b(unique_ptr_039c::op_deref_25a1(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_i8_ptr_i32(
        this: *mut Self,
        __args: *mut pair_const_i8_ptr_i32,
    ) -> unique_ptr_039c {
        let na: *mut allocator_ef50 = Self::__node_alloc(this);
        let mut h = unique_ptr_039c::new_35ac(
            allocator_traits_4d06::allocate(na, 1),
            __tree_node_destructor_82ed::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_67dc(unique_ptr_039c::op_deref_25a1(&raw const h), *na, __args);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_5083 {
    pub unsafe fn __construct_node_2551(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_08377,
        __args_3: *mut tuple,
    ) -> unique_ptr_abec {
        let na: *mut allocator_4eb6 = Self::__node_alloc(this);
        let mut h = unique_ptr_abec::new_4609(
            allocator_traits_57e8::allocate(na, 1),
            __tree_node_destructor_b5a7::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8c3b(unique_ptr_abec::op_deref_8038(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_abec::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}
