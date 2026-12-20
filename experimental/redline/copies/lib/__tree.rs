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

use crate::experimental::redline::copies::lib::__memory::construct_at::{
    __construct_at_2c8e, __construct_at_32ea, __construct_at_3f03, __construct_at_6b37, __construct_at_7c7e,
    __construct_at_ae4a, __construct_at_ede0,
};
use crate::experimental::redline::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_string_Lambda_049c, __try_key_extraction_string_Lambda_6aa9,
    __try_key_extraction_string_Lambda_ed1b, __try_key_extraction_string_Lambda_f264,
    __try_key_extraction_string_view_6f77, __try_key_extraction_u32_Lambda_Lambda_u32_ref,
    __try_key_extraction_usize_Lambda_742a, __try_key_extraction_usize_Lambda_c1dc,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::{allocator, allocator_2146, allocator_37d1, allocator_ae49, allocator_e372};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::{
    __Cr___static_fancy_pointer_cast_T_245_164bf, __Cr___static_fancy_pointer_cast_T_245_ec713,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_473f_6473f, __Cr_unique_ptr_a730_aa730, unique_ptr_23fa, unique_ptr_4fde, unique_ptr_67ba,
    unique_ptr_7285, unique_ptr_b877, unique_ptr_c19f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_3152___emplace_unique_e49c_Lambda_1078,
    __tree_3152___emplace_unique_e49c_Lambda_1090, __tree_6f32, __tree_6f32___emplace_unique_900a_Lambda_1078,
    __tree_6f32___emplace_unique_900a_Lambda_1090, __tree_6f32___tree_deleter, __tree_8156,
    __tree_8156___emplace_unique_6ea8_Lambda_1078, __tree_8156___emplace_unique_6ea8_Lambda_1090,
    __tree_8156___tree_deleter, __tree_9077, __tree_b6eb, __tree_b6eb___emplace_unique_21c2_Lambda_1078,
    __tree_b6eb___emplace_unique_21c2_Lambda_1090, __tree_bf3c, __tree_bf3c___emplace_unique_1627_Lambda_1078,
    __tree_bf3c___emplace_unique_1627_Lambda_1090, __tree_c2e5, __tree_c2e5___emplace_unique_64b3_Lambda_1078,
    __tree_c2e5___emplace_unique_64b3_Lambda_1090, __tree_c2e5___tree_deleter,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_380e, __tree_iterator_60b0, __tree_iterator_7a8e,
    __tree_iterator_a2c5, __tree_iterator_a6a2, __tree_iterator_af2b, __tree_iterator_string_d3f1, __tree_max,
    __tree_node_2f8d, __tree_node_87f1, __tree_node_base_void_ptr, __tree_node_destructor, __tree_node_string_void_ptr,
    __tree_string_less_allocator_string,
    __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078,
    __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090,
    __tree_u32_less_u32_allocator_u32, __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186,
    __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::make_transparent::__Cr___as_transparent_T_47_711c7;
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_string_const_string,
    pair_const_string_map_string_usize, pair_const_string_vector_Hit, pair_const_string_view_i32,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::{__lazy_synth_three_way_comparator_3d94, __map_value_compare_const_string_3438};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_bb6fb};
use crate::opaque::{
    __value_type_const_string_const_string, __value_type_string_map_string_usize, __value_type_string_vector_Hit,
    __value_type_string_view_i32,
};

impl __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize> {
    #[inline]
    pub unsafe fn ctor_4615(
        this: *mut Self,
        __na: allocator_2146,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_2146>::construct_bc3f(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    #[inline]
    pub unsafe fn ctor_5143(
        this: *mut Self,
        __na: allocator_37d1,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_5495(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit> {
    #[inline]
    pub unsafe fn ctor_6e4a(
        this: *mut Self,
        __na: allocator_e372,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_e372>::construct_308c(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32> {
    #[inline]
    pub unsafe fn ctor_49cc(
        this: *mut Self,
        __na: allocator_ae49,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_view_ref_bb6fb,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ae49>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_178b7::<
            allocator_ae49,
            basic_string_view<i8, char_traits_i8>,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_87f1 {
    #[inline]
    pub unsafe fn ctor_8e0e(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const usize>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_b06a(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_2f8d {
    #[inline]
    pub unsafe fn ctor_8c3b(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut usize>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_92067::<
            usize,
            usize,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_8441(this: *mut Self, __na: allocator<Self>, __args: basic_string_view<i8, char_traits_i8>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_T_string_ptr_string_view_ref_361(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<allocator_2146> {
    #[inline]
    pub unsafe fn call___tree_node_baff_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_2146>::destroy_695d(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_string_map_string_usize, pair_const_string_map_string_usize>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_2146>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_e372> {
    #[inline]
    pub unsafe fn call___tree_node_2050_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_e372>::destroy_pair_const_string_vector_Hit_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_vector_Hit, pair_const_string_vector_Hit>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_e372>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_87f1>> {
    #[inline]
    pub unsafe fn call___tree_node_87f1_ptr(this: *mut Self, __p: *mut __tree_node_87f1) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_87f1>>::destroy_pair_const_usize_SignatureInfo_0(
                *(*this).__na_,
                __tree_node_87f1::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_87f1>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_9077 {
    #[inline]
    pub unsafe fn op_assign___tree_3152_ref(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign___tree_3152_ref(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __emplace_unique_e49c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_049c(
            __tree_3152___emplace_unique_e49c_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3152___emplace_unique_e49c_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __move_assign___tree_3152_ref(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_destroy_T_f5061(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >((*Self::__end_node(this)).__left_),
        );
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_const_string_3438::op_assign___map_value_compare_string_d2b3_ref(
            this as *mut __map_value_compare_const_string_3438,
            __t as *mut __map_value_compare_const_string_3438,
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_ec713::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }

    pub unsafe fn __construct_node_0afa(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7c7e(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn __Cr_dtor_02a4f(this: *mut Self) {
        Self::destroy___tree_node_baff_ptr(
            this,
            Self::__root::<
                __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_6ea8(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_380e, bool> {
        __try_key_extraction_string_Lambda_6aa9(
            __tree_8156___emplace_unique_6ea8_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_8156___emplace_unique_6ea8_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_baff_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
    ) {
        __tree_8156___tree_deleter::call___tree_node_baff_ptr(
            &mut __tree_8156___tree_deleter::new(this as *mut allocator_2146),
            __nd,
        );
    }

    pub unsafe fn __construct_node_cb9f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_67ba {
        let na = Self::__node_alloc::<allocator_2146>(this);
        let mut h = unique_ptr_67ba::new_T_T_176(
            allocator_traits::<allocator_2146>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_2146>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_3f03(unique_ptr_67ba::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_67ba::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn __Cr_dtor_556cb(this: *mut Self) {
        Self::destroy___tree_node_2050_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_900a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_60b0, bool> {
        __try_key_extraction_string_Lambda_f264(
            __tree_6f32___emplace_unique_900a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_6f32___emplace_unique_900a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_2050_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
    ) {
        __tree_6f32___tree_deleter::call___tree_node_2050_ptr(
            &mut __tree_6f32___tree_deleter::new(this as *mut allocator_e372),
            __nd,
        );
    }

    pub unsafe fn __construct_node_a9ac(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_c19f {
        let na = Self::__node_alloc::<allocator_e372>(this);
        let mut h = unique_ptr_c19f::new_T_T_176(
            allocator_traits::<allocator_e372>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_e372>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ede0(unique_ptr_c19f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_c19f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn __Cr_dtor_46204(this: *mut Self) {
        Self::destroy___tree_node_87f1_ptr(this, Self::__root::<__tree_node_87f1>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_64b3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const usize>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_7a8e, bool> {
        __try_key_extraction_usize_Lambda_742a(
            __tree_c2e5___emplace_unique_64b3_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_c2e5___emplace_unique_64b3_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_87f1_ptr(this: *mut Self, __nd: *mut __tree_node_87f1) {
        __tree_c2e5___tree_deleter::call___tree_node_87f1_ptr(
            &mut __tree_c2e5___tree_deleter::new(this as *mut allocator<__tree_node_87f1>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_465e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const usize>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_b877 {
        let na = Self::__node_alloc::<allocator<__tree_node_87f1>>(this);
        let mut h = unique_ptr_b877::new_T_T_176(
            allocator_traits::<allocator<__tree_node_87f1>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_87f1>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_32ea(unique_ptr_b877::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_b877::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn __emplace_unique_21c2(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_view_ref_bb6fb,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a6a2, bool> {
        __try_key_extraction_string_view_6f77(
            __tree_b6eb___emplace_unique_21c2_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b6eb___emplace_unique_21c2_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn find_string_view(
        this: *mut Self,
        __key: *const basic_string_view<i8, char_traits_i8>,
    ) -> __tree_iterator_a6a2 {
        let mut parts = Self::__Cr___find_equal_string_view_string_view_ref_1944_28593(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>>(this);
        }
        __tree_iterator_a6a2::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
        >(*match_))
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __Cr___find_equal_string_view_string_view_ref_1944_28593(
        this: *mut Self,
        __v: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd =
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<basic_string_view<i8, char_traits_i8>, i32>(
            *Self::__Cr_value_comp_675a7(this),
        );
        let comp = __lazy_synth_three_way_comparator_3d94::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_3d94::call_string_view_ref_pair_const_string_view_i32_ref_(
                &raw const comp,
                *__v,
                __Cr___tree_node_c55ed::<__value_type_string_view_i32, pair_const_string_view_i32>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_8527(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_string_view_ref_bb6fb,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_4fde {
        let na = Self::__node_alloc::<allocator_ae49>(this);
        let mut h = unique_ptr_4fde::new_T_T_176(
            allocator_traits::<allocator_ae49>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ae49>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6b37(unique_ptr_4fde::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_4fde::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn __emplace_unique_1627(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut usize>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a2c5, bool> {
        __try_key_extraction_usize_Lambda_c1dc(
            __tree_bf3c___emplace_unique_1627_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_bf3c___emplace_unique_1627_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_70e5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut usize>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_a730_aa730 {
        let na = Self::__node_alloc::<allocator<__tree_node_2f8d>>(this);
        let mut h = __Cr_unique_ptr_a730_aa730::new_T_T_176(
            allocator_traits::<allocator<__tree_node_2f8d>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_2f8d>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2c8e(__Cr_unique_ptr_a730_aa730::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_a730_aa730::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __emplace_unique_string_view_ref(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        __try_key_extraction_string_Lambda_ed1b(
            __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_string_view_ref(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> unique_ptr_23fa {
        let na = Self::__node_alloc::<allocator<__tree_node_string_void_ptr>>(this);
        let mut h = unique_ptr_23fa::new_T_T_176(
            allocator_traits::<allocator<__tree_node_string_void_ptr>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_string_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ae4a(unique_ptr_23fa::op_deref(&raw const h), *na, *__args);
        (*unique_ptr_23fa::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_8156___emplace_unique_6ea8_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_02837(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_380e, bool> {
        let mut parts = __tree_8156::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_8156::__construct_node_cb9f((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_8156::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_67ba::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_67ba::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_380e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_380e::new_T(r), inserted)
    }
}

impl __tree_3152___emplace_unique_e49c_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_d9628(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts = __tree_9077::__Cr___find_equal_string_ref_1944_a90bb((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_9077::__construct_node_0afa((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_9077::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_6f32___emplace_unique_900a_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_44c65(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_60b0, bool> {
        let mut parts = __tree_6f32::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_6f32::__construct_node_a9ac((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_6f32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_c19f::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_c19f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_60b0, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_60b0::new_T(r), inserted)
    }
}

impl __tree_b6eb___emplace_unique_21c2_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_view_ref(
        this: *const Self,
        __key: *const basic_string_view<i8, char_traits_i8>,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_view_ref_bb6fb,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a6a2, bool> {
        let mut parts = __tree_b6eb::__Cr___find_equal_string_view_string_view_ref_1944_28593((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b6eb::__construct_node_8527((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_b6eb::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_4fde::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_4fde::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a6a2, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a6a2::new_T(r), inserted)
    }
}

impl __tree_c2e5___emplace_unique_64b3_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_cd54a(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const usize>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_7a8e, bool> {
        let mut parts = __tree_c2e5::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_87f1>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_c2e5::__construct_node_465e((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_c2e5::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_87f1, __tree_node_base_void_ptr>(
                    unique_ptr_b877::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_b877::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_7a8e, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_7a8e::new_T(r), inserted)
    }
}

impl __tree_bf3c___emplace_unique_1627_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_65af5(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut usize>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a2c5, bool> {
        let mut parts = __tree_bf3c::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_2f8d>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_bf3c::__construct_node_70e5((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_bf3c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_2f8d, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_a730_aa730::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_a730_aa730::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a2c5, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a2c5::new_T(r), inserted)
    }
}

impl __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args2: *mut basic_string_view<i8, char_traits_i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        let mut h = __tree_string_less_allocator_string::__construct_node_string_view_ref((*this).this_, __args2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_string_less_allocator_string::__Cr___find_equal_string_ref_1944_8ac23(
            (*this).this_,
            __tree_node_string_void_ptr::__get_value(unique_ptr_23fa::__Cr_op_arrow_const_1ffd7(&raw const h)),
        );
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_string_less_allocator_string::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_23fa::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_string_d3f1, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_string_d3f1::new_T(r),
            inserted,
        )
    }
}

impl __tree_u32_less_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __insert_range_unique_bb9b(
        this: *mut Self,
        mut __first: __wrap_iter<*mut u32>,
        __last: __wrap_iter<*mut u32>,
    ) {
        if __Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
            return;
        }
        if Self::__root::<__Cr___tree_node_51565<u32>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u32>, __tree_node_base_void_ptr>(
                    unique_ptr_7285::release(
                        &mut rt::scoped(Self::__Cr___construct_node_T_2042_24ff5(this, *__first.op_deref())).0,
                    ),
                ),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u32>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<u32>,
            __tree_node_base_void_ptr,
        >(Self::__root::<__Cr___tree_node_51565<u32>>(this))));
        while !__Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
            __try_key_extraction_u32_Lambda_Lambda_u32_ref(
                __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first.op_deref(),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

impl __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186 {
    #[inline]
    pub unsafe fn call_u32_ref(this: *const Self, __key: *const u32, __val: *mut u32) {
        if (*__tree_u32_less_u32_allocator_u32::__Cr_value_comp_675a7((*this).this_))
            .call_u32_ref(*<__Cr___tree_node_51565<u32>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_u32_less_u32_allocator_u32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_u32_less_u32_allocator_u32::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<u32>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u32>, __tree_node_base_void_ptr>(
                    unique_ptr_7285::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_7285::release(&raw mut nd);
        } else {
            let mut parts = __tree_u32_less_u32_allocator_u32::__find_equal_u32((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 =
                    __tree_u32_less_u32_allocator_u32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_u32_less_u32_allocator_u32::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_51565<u32>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_7285::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_8156___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_baff_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_baff_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_2146>::destroy_695d(*(*this).__alloc_, __Cr___tree_node_c55ed::<__value_type_string_map_string_usize, pair_const_string_map_string_usize>::__get_value(__ptr));
        allocator_traits::<allocator_2146>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_baff_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
            >(right),
        );
    }
}

impl __tree_6f32___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_2050_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_2050_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_e372>::destroy_pair_const_string_vector_Hit_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_vector_Hit, pair_const_string_vector_Hit>::__get_value(__ptr),
        );
        allocator_traits::<allocator_e372>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_2050_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
            >(right),
        );
    }
}

impl __tree_c2e5___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_87f1_ptr(this: *mut Self, __ptr: *mut __tree_node_87f1) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_87f1_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_87f1>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_87f1>>::destroy_pair_const_usize_SignatureInfo_0(
            *(*this).__alloc_,
            __tree_node_87f1::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_87f1>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_87f1_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_87f1>(right),
        );
    }
}
