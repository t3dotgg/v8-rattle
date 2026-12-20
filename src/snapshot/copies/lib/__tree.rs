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

use crate::lib::__memory::allocator::{allocator, allocator_ef50};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::unique_ptr::{unique_ptr_039c, unique_ptr_abec};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_5083, __tree_5083___emplace_unique_dc20_Lambda_1078,
    __tree_5083___emplace_unique_dc20_Lambda_1090, __tree_5083___tree_deleter, __tree_dd3b,
    __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1078, __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090,
    __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1078,
    __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_iterator_988f, __tree_iterator_d758, __tree_node_8a31, __tree_node_base_void_ptr, __tree_node_destructor,
};
use crate::lib::__type_traits::make_transparent::__Cr___as_transparent_T_47_711c7;
use crate::lib::__utility::pair::{__Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_string_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::{__Cr___lazy_synth_three_way_comparator_32153, __map_value_compare_string_e15c};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__value_type_string_i32;
use crate::src::snapshot::copies::lib::__memory::construct_at::{
    __construct_at_496b, __construct_at_67dc, __construct_at_8c3b,
};
use crate::src::snapshot::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_string_Lambda_577a, __try_key_extraction_string_Lambda_931e,
    __try_key_extraction_u32_Lambda_75c1,
};

impl __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    #[inline]
    pub unsafe fn ctor_a531(this: *mut Self, __na: allocator_ef50, __args: *const i8, __args_3: *mut i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ef50>::construct_i8_ptr_ref::<i32>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn ctor_1071(this: *mut Self, __na: allocator_ef50, __args: *mut pair<*const i8, i32>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ef50>::construct_4c09(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_8a31 {
    #[inline]
    pub unsafe fn ctor_cd24(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const u32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_7297(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_destructor<allocator<__tree_node_8a31>> {
    #[inline]
    pub unsafe fn call___tree_node_8a31_ptr(this: *mut Self, __p: *mut __tree_node_8a31) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_8a31>>::destroy_pair_const_u32_list_RootIndex_0(
                *(*this).__na_,
                __tree_node_8a31::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_8a31>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_5083 {
    #[inline]
    pub unsafe fn __Cr_dtor_79027(this: *mut Self) {
        Self::destroy___tree_node_8a31_ptr(this, Self::__root::<__tree_node_8a31>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_dc20(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d758, bool> {
        __try_key_extraction_u32_Lambda_75c1(
            __tree_5083___emplace_unique_dc20_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_5083___emplace_unique_dc20_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_8a31_ptr(this: *mut Self, __nd: *mut __tree_node_8a31) {
        __tree_5083___tree_deleter::call___tree_node_8a31_ptr(
            &mut __tree_5083___tree_deleter::new(this as *mut allocator<__tree_node_8a31>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_2551(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_abec {
        let na = Self::__node_alloc::<allocator<__tree_node_8a31>>(this);
        let mut h = unique_ptr_abec::new_T_T_176(
            allocator_traits::<allocator<__tree_node_8a31>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_8a31>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8c3b(unique_ptr_abec::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_abec::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn __emplace_unique_i8_ptr_ref_i32(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> pair<__tree_iterator_988f, bool> {
        __try_key_extraction_string_Lambda_931e(
            __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i8_ptr_i32(
        this: *mut Self,
        __args: *mut pair<*const i8, i32>,
    ) -> pair<__tree_iterator_988f, bool> {
        __try_key_extraction_string_Lambda_577a(
            __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_pair_const_string_i32(
        this: *mut Self,
        __v: *const pair_const_string_i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<basic_string<i8>, i32>(*Self::__Cr_value_comp_675a7(this));
        let comp = <__Cr___lazy_synth_three_way_comparator_32153<__map_value_compare_string_e15c, pair_const_string_i32>>::__Cr_new_T_3e86d(&raw const transparent);
        loop {
            let comp_res = <__Cr___lazy_synth_three_way_comparator_32153<
                __map_value_compare_string_e15c,
                pair_const_string_i32,
            >>::__Cr_call_T_T_const_b6819(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_i8_ptr_ref_i32(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> unique_ptr_039c {
        let na = Self::__node_alloc::<allocator_ef50>(this);
        let mut h = unique_ptr_039c::new_T_T_176(
            allocator_traits::<allocator_ef50>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ef50>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_496b(unique_ptr_039c::op_deref(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_const_i8_ptr_i32(
        this: *mut Self,
        __args: *mut pair<*const i8, i32>,
    ) -> unique_ptr_039c {
        let na = Self::__node_alloc::<allocator_ef50>(this);
        let mut h = unique_ptr_039c::new_T_T_176(
            allocator_traits::<allocator_ef50>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ef50>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_67dc(unique_ptr_039c::op_deref(&raw const h), *na, __args);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_5083___emplace_unique_dc20_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_65c24(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d758, bool> {
        let mut parts = __tree_5083::__Cr___find_equal_u32_ref_1944_c6163((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8a31>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_5083::__construct_node_2551((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_5083::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_8a31, __tree_node_base_void_ptr>(
                    unique_ptr_abec::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_abec::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d758, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d758::new_T(r), inserted)
    }
}

impl __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090 {
    #[inline]
    pub unsafe fn call_i8_ptr_ref(
        this: *const Self,
        __args2: *mut *const i8,
        __args2_2: *mut i32,
    ) -> pair<__tree_iterator_988f, bool> {
        let mut h = __tree_dd3b::__construct_node_i8_ptr_ref_i32((*this).this_, __args2, __args2_2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_dd3b::__find_equal_pair_const_string_i32(
            (*this).this_,
            __Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::__get_value(
                unique_ptr_039c::__Cr_op_arrow_const_1ffd7(&raw const h),
            ),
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
            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_039c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_988f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_988f::new_T(r), inserted)
    }
}

impl __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090 {
    #[inline]
    pub unsafe fn call_pair_const_i8_ptr_i32_ref(
        this: *const Self,
        __args2: *mut pair<*const i8, i32>,
    ) -> pair<__tree_iterator_988f, bool> {
        let mut h = __tree_dd3b::__construct_node_pair_const_i8_ptr_i32((*this).this_, __args2);
        let _h = rt::guard(&raw mut h);
        let mut parts = __tree_dd3b::__find_equal_pair_const_string_i32(
            (*this).this_,
            __Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::__get_value(
                unique_ptr_039c::__Cr_op_arrow_const_1ffd7(&raw const h),
            ),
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
            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_039c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_988f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_988f::new_T(r), inserted)
    }
}

impl __tree_5083___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_8a31_ptr(this: *mut Self, __ptr: *mut __tree_node_8a31) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_8a31_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8a31>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_8a31>>::destroy_pair_const_u32_list_RootIndex_0(
            *(*this).__alloc_,
            __tree_node_8a31::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_8a31>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_8a31_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_8a31>(right),
        );
    }
}
