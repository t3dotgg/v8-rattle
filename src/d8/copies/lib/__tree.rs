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

use crate::include::v8_isolate::Isolate;
use crate::lib::__memory::allocator::{allocator, allocator_1706, allocator_6ad8, allocator_ebb0};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1a9f_01a9f, __Cr_unique_ptr_8323_18323, __Cr_unique_ptr_996c_f996c, unique_ptr_24fd,
    unique_ptr_60e4,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_e4bd9, __tree_1433, __tree_2746,
    __tree_2746___emplace_unique_3f45_Lambda_1078, __tree_2746___emplace_unique_3f45_Lambda_1090,
    __tree_2746___tree_deleter, __tree_32b9, __tree_32b9___emplace_unique_257a_Lambda_1078,
    __tree_32b9___emplace_unique_257a_Lambda_1090, __tree_bcbe, __tree_bcbe___emplace_unique_3025_Lambda_1078,
    __tree_bcbe___emplace_unique_3025_Lambda_1090, __tree_const_iterator_05fa, __tree_const_iterator_094e,
    __tree_const_iterator_2ee8, __tree_const_iterator_33fb, __tree_d522, __tree_daff,
    __tree_daff___emplace_unique_a8d5_Lambda_1078, __tree_daff___emplace_unique_a8d5_Lambda_1090,
    __tree_daff___tree_deleter, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_f33f,
    __tree_f33f___emplace_unique_5f97_Lambda_1078, __tree_f33f___emplace_unique_5f97_Lambda_1090,
    __tree_f33f___tree_deleter, __tree_iterator_538c, __tree_iterator_8861, __tree_iterator_9024, __tree_iterator_a414,
    __tree_iterator_a665, __tree_iterator_c53f, __tree_iterator_ce59, __tree_node_60e9,
    __tree_node___value_type_u32_u32_void_ptr, __tree_node_base_void_ptr, __tree_node_c5ae, __tree_node_destructor,
    __tree_node_shared_ptr_Worker_void_ptr,
};
use crate::lib::__type_traits::make_transparent::__Cr___as_transparent_T_47_711c7;
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_9589, pair_Global_Context_Global_Function,
    pair_Global_Function_Global_Context, pair_ef31, pair_f574,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::__lazy_synth_three_way_comparator_a463;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_pair_string_ScriptType_ref};
use crate::opaque::{__value_type, __value_type_1711, __value_type_4569, __value_type_73d7};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_57d1, __construct_at_68eb, __construct_at_9884, __construct_at_fc2c, __construct_at_fc9c,
};
use crate::src::d8::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_0c9b, __try_key_extraction_1643, __try_key_extraction_Isolate_ptr_dea1,
    __try_key_extraction_string_Lambda_3cbb, __try_key_extraction_u32_Lambda_3008,
};
use crate::src::d8::d8::Worker;

impl __Cr___tree_node_c55ed<__value_type_4569, pair_f574> {
    #[inline]
    pub unsafe fn ctor_9228(
        this: *mut Self,
        __na: allocator_6ad8,
        __args: piecewise_construct_t,
        __args_3: tuple_pair_string_ScriptType_ref,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_6ad8>::construct_27e4(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_1711, pair_ef31> {
    #[inline]
    pub unsafe fn ctor_25e2(
        this: *mut Self,
        __na: allocator_1706,
        __args: shared_ptr<Worker, *mut Worker>,
        __args_3: *mut pair_Global_Context_Global_Function,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_1706>::construct_2303(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_60e9 {
    #[inline]
    pub unsafe fn ctor_0a12(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const string>,
        __args_4: __Cr_tuple_39ed7<*mut TimeTicks>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_52ee(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_u32_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_8aa0(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut u32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_95cfb::<
            allocator<Self>,
            u32,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_c5ae {
    #[inline]
    pub unsafe fn ctor_142b(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_fc7d(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_destructor<allocator_6ad8> {
    #[inline]
    pub unsafe fn call___tree_node_6a53_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_6ad8>::destroy_7b94(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_4569, pair_f574>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_6ad8>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_1706> {
    #[inline]
    pub unsafe fn call___tree_node_d746_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_1706>::destroy_11eb(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_1711, pair_ef31>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_1706>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_c5ae>> {
    #[inline]
    pub unsafe fn call___tree_node_c5ae_ptr(this: *mut Self, __p: *mut __tree_node_c5ae) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_c5ae>>::destroy_0883(
                *(*this).__na_,
                __tree_node_c5ae::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_c5ae>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn __Cr_dtor_6f993(this: *mut Self) {
        Self::destroy___tree_node_6a53_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_4569, pair_f574>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_3f45(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_string_ScriptType_ref,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_9024, bool> {
        __try_key_extraction_1643(
            __tree_2746___emplace_unique_3f45_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_2746___emplace_unique_3f45_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_6a53_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
    ) {
        __tree_2746___tree_deleter::call___tree_node_6a53_ptr(
            &mut __tree_2746___tree_deleter::new(this as *mut allocator_6ad8),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_f8af1(this: *mut Self) {
        Self::destroy___tree_node_6a53_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_4569, pair_f574>>(this),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    pub unsafe fn __construct_node_1b5c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_string_ScriptType_ref,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_60e4 {
        let na = Self::__node_alloc::<allocator_6ad8>(this);
        let mut h = unique_ptr_60e4::new_T_T_176(
            allocator_traits::<allocator_6ad8>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_6ad8>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_fc9c(unique_ptr_60e4::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_60e4::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __Cr_dtor_18ddc(this: *mut Self) {
        Self::destroy___tree_node_d746_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_5f97(
        this: *mut Self,
        __args: *const shared_ptr<Worker, *mut Worker>,
        __args_2: *mut pair_Global_Context_Global_Function,
    ) -> pair<__tree_iterator_a665, bool> {
        __try_key_extraction_0c9b(
            __tree_f33f___emplace_unique_5f97_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_f33f___emplace_unique_5f97_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_1259_d5d53(
        this: *mut Self,
        __key: *const shared_ptr<Worker, *mut Worker>,
    ) -> __tree_iterator_a665 {
        let mut parts = Self::__find_equal_shared_ptr_Worker(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(this);
        }
        __tree_iterator_a665::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_const_1267_94258(
        this: *const Self,
        __key: *const shared_ptr<Worker, *mut Worker>,
    ) -> __tree_const_iterator_05fa {
        let mut parts = Self::__Cr___find_equal_shared_ptr_Worker_shared_ptr_Worker_ref_const_1437_5d570(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(this);
        }
        __tree_const_iterator_05fa::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_shared_ptr_Worker_shared_ptr_Worker_ref_const_1437_5d570(
        this: *const Self,
        __v: *const shared_ptr<Worker, *mut Worker>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_shared_ptr_Worker(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn destroy___tree_node_d746_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
    ) {
        __tree_f33f___tree_deleter::call___tree_node_d746_ptr(
            &mut __tree_f33f___tree_deleter::new(this as *mut allocator_1706),
            __nd,
        );
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_shared_ptr_Worker(
        this: *mut Self,
        __v: *const shared_ptr<Worker, *mut Worker>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<
            shared_ptr<Worker, *mut Worker>,
            pair_Global_Context_Global_Function,
        >(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_a463::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_a463::call_shared_ptr_Worker_ref(
                &raw const comp,
                *__v,
                __Cr___tree_node_c55ed::<__value_type_1711, pair_ef31>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_65fe(
        this: *mut Self,
        __args: *const shared_ptr<Worker, *mut Worker>,
        __args_2: *mut pair_Global_Context_Global_Function,
    ) -> unique_ptr_24fd {
        let na = Self::__node_alloc::<allocator_1706>(this);
        let mut h = unique_ptr_24fd::new_T_T_176(
            allocator_traits::<allocator_1706>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_1706>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_57d1(unique_ptr_24fd::op_deref(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_24fd::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_05fa(
        this: *mut Self,
        __p: __tree_const_iterator_05fa,
    ) -> __tree_iterator_a665 {
        let np = __tree_const_iterator_05fa::__get_np(&raw const __p);
        let r =
            Self::__Cr___remove_node_pointer_T_9e139::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(this, np);
        let na = Self::__node_alloc::<allocator_1706>(this);
        allocator_traits::<allocator_1706>::destroy_11eb(
            *na,
            __tree_const_iterator_05fa::__Cr_op_deref_const_5e1ef(&raw const __p) as *mut pair_ef31,
        );
        allocator_traits::<allocator_1706>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __Cr___erase_unique_shared_ptr_Worker_shared_ptr_Worker_ref_2222_ae4f0(
        this: *mut Self,
        __k: *const shared_ptr<Worker, *mut Worker>,
    ) -> usize {
        let i = Self::__Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_1259_d5d53(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type_1711, __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(
            i,
            Self::end::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_05fa(this, __tree_const_iterator_05fa::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn __Cr_dtor_358a6(this: *mut Self) {
        Self::destroy___tree_node_c5ae_ptr(this, Self::__root::<__tree_node_c5ae>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_a8d5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_538c, bool> {
        __try_key_extraction_Isolate_ptr_dea1(
            __tree_daff___emplace_unique_a8d5_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_daff___emplace_unique_a8d5_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_c5ae_ptr(this: *mut Self, __nd: *mut __tree_node_c5ae) {
        __tree_daff___tree_deleter::call___tree_node_c5ae_ptr(
            &mut __tree_daff___tree_deleter::new(this as *mut allocator<__tree_node_c5ae>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_8d9c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_1a9f_01a9f {
        let na = Self::__node_alloc::<allocator<__tree_node_c5ae>>(this);
        let mut h = __Cr_unique_ptr_1a9f_01a9f::new_T_T_176(
            allocator_traits::<allocator<__tree_node_c5ae>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_c5ae>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_68eb(__Cr_unique_ptr_1a9f_01a9f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_1a9f_01a9f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_094e(
        this: *mut Self,
        __p: __tree_const_iterator_094e,
    ) -> __tree_iterator_538c {
        let np = __tree_const_iterator_094e::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_c5ae>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_c5ae>>(this);
        allocator_traits::<allocator<__tree_node_c5ae>>::destroy_0883(
            *na,
            __tree_const_iterator_094e::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<*mut Isolate, pair_Global_Function_Global_Context>,
        );
        allocator_traits::<allocator<__tree_node_c5ae>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_Isolate_ptr(this: *mut Self, __k: *const *mut Isolate) -> usize {
        let i = Self::__Cr_find_T_1259_0b759(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<*mut Isolate, pair_Global_Function_Global_Context>, __tree_node_c5ae>(
            i,
            Self::end::<__tree_node_c5ae>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_094e(this, __tree_const_iterator_094e::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn __emplace_unique_3025(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const string>,
        __args_3: *mut __Cr_tuple_39ed7<*mut TimeTicks>,
    ) -> pair<__tree_iterator_a414, bool> {
        __try_key_extraction_string_Lambda_3cbb(
            __tree_bcbe___emplace_unique_3025_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_bcbe___emplace_unique_3025_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_56cf(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const string>,
        __args_3: *mut __Cr_tuple_39ed7<*mut TimeTicks>,
    ) -> __Cr_unique_ptr_996c_f996c {
        let na = Self::__node_alloc::<allocator<__tree_node_60e9>>(this);
        let mut h = __Cr_unique_ptr_996c_f996c::new_T_T_176(
            allocator_traits::<allocator<__tree_node_60e9>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_60e9>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_9884(__Cr_unique_ptr_996c_f996c::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_996c_f996c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_32b9 {
    #[inline]
    pub unsafe fn __emplace_unique_257a(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ce59, bool> {
        __try_key_extraction_u32_Lambda_3008(
            __tree_32b9___emplace_unique_257a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_32b9___emplace_unique_257a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_u32(this: *mut Self, __v: *const u32) -> __tree_iterator_ce59 {
        __tree_iterator_ce59::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_0_u32(this, __v),
        )
    }

    pub unsafe fn __construct_node_2c41(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*mut u32>,
        __args_3: __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_8323_18323 {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_u32_u32_void_ptr>>(this);
        let mut h = __Cr_unique_ptr_8323_18323::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_u32_u32_void_ptr>>::__Cr_allocate_T_usize_1ae15(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node___value_type_u32_u32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_fc2c(__Cr_unique_ptr_8323_18323::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*__Cr_unique_ptr_8323_18323::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_2746___emplace_unique_3f45_Lambda_1078 {
    #[inline]
    pub unsafe fn call_pair_string_ScriptType_ref(
        this: *const Self,
        __key: *const pair<string, i32>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_pair_string_ScriptType_ref,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_9024, bool> {
        let mut parts = __tree_2746::__Cr___find_equal_T_1944_01619((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_2746::__construct_node_1b5c((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_2746::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_60e4::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_60e4::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_9024, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_9024::new_T(r), inserted)
    }
}

impl __tree_f33f___emplace_unique_5f97_Lambda_1078 {
    #[inline]
    pub unsafe fn call_shared_ptr_Worker_ref(
        this: *const Self,
        __key: *const shared_ptr<Worker, *mut Worker>,
        __args2: *const shared_ptr<Worker, *mut Worker>,
        __args2_3: *mut pair_Global_Context_Global_Function,
    ) -> pair<__tree_iterator_a665, bool> {
        let mut parts = __tree_f33f::__find_equal_shared_ptr_Worker((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f33f::__construct_node_65fe((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_f33f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_24fd::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_24fd::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a665, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a665::new_T(r), inserted)
    }
}

impl __tree_bcbe___emplace_unique_3025_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_5ea20(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const string>,
        __args2_4: *mut __Cr_tuple_39ed7<*mut TimeTicks>,
    ) -> pair<__tree_iterator_a414, bool> {
        let mut parts = __tree_bcbe::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_60e9>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_bcbe::__construct_node_56cf((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_bcbe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_60e9, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_996c_f996c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_996c_f996c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a414, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a414::new_T(r), inserted)
    }
}

impl __tree_32b9___emplace_unique_257a_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_07712(
        this: *const Self,
        __key: *const u32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_ce59, bool> {
        let mut parts = __tree_32b9::__Cr___find_equal_u32_ref_1944_76ddb((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_u32_u32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_32b9::__construct_node_2c41((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_32b9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_u32_u32_void_ptr,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_8323_18323::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_8323_18323::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ce59, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_ce59::new_T(r), inserted)
    }
}

impl __tree_daff___emplace_unique_a8d5_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_Isolate_ptr_ref_piecewise_construct_t_ref_tuple_bc774(
        this: *const Self,
        __key: *const *mut Isolate,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_538c, bool> {
        let mut parts = __tree_daff::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c5ae>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_daff::__construct_node_8d9c((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_daff::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_c5ae, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_1a9f_01a9f::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_1a9f_01a9f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_538c, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_538c::new_T(r), inserted)
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_1259_33c70(
        this: *mut Self,
        __key: *const shared_ptr<Worker, *mut Worker>,
    ) -> __tree_iterator_8861 {
        let mut parts = Self::__Cr___find_equal_T_1944_13ad9(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_shared_ptr_Worker_void_ptr>(this);
        }
        __tree_iterator_8861::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_shared_ptr_Worker_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_const_1267_34305(
        this: *const Self,
        __key: *const shared_ptr<Worker, *mut Worker>,
    ) -> __tree_const_iterator_33fb {
        let mut parts = Self::__Cr___find_equal_shared_ptr_Worker_shared_ptr_Worker_ref_const_1437_4a5e6(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node_shared_ptr_Worker_void_ptr>(this);
        }
        __tree_const_iterator_33fb::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_shared_ptr_Worker_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_shared_ptr_Worker_shared_ptr_Worker_ref_const_1437_4a5e6(
        this: *const Self,
        __v: *const shared_ptr<Worker, *mut Worker>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_T_1944_13ad9(this as *mut Self, __v)
    }

    pub unsafe fn erase___tree_const_iterator_33fb(
        this: *mut Self,
        __p: __tree_const_iterator_33fb,
    ) -> __tree_iterator_8861 {
        let np = __tree_const_iterator_33fb::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_shared_ptr_Worker_void_ptr>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_shared_ptr_Worker_void_ptr>>(this);
        allocator_traits::<allocator<__tree_node_shared_ptr_Worker_void_ptr>>::__Cr_destroy_T_T_372_d99d5::<
            Worker,
            *mut Worker,
        >(
            *na,
            __tree_const_iterator_33fb::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut shared_ptr<Worker, *mut Worker>,
        );
        allocator_traits::<allocator<__tree_node_shared_ptr_Worker_void_ptr>>::__Cr_deallocate_T_T_usize_3a201(
            na, np, 1,
        );
        r
    }

    pub unsafe fn __Cr___erase_unique_shared_ptr_Worker_shared_ptr_Worker_ref_2222_c51d0(
        this: *mut Self,
        __k: *const shared_ptr<Worker, *mut Worker>,
    ) -> usize {
        let i = Self::__Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_1259_33c70(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<shared_ptr<Worker, *mut Worker>, __tree_node_shared_ptr_Worker_void_ptr>(
            i,
            Self::end::<__tree_node_shared_ptr_Worker_void_ptr>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_33fb(this, __tree_const_iterator_33fb::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_2746___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_6a53_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_6a53_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_6ad8>::destroy_7b94(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_4569, pair_f574>::__get_value(__ptr),
        );
        allocator_traits::<allocator_6ad8>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_6a53_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
            >(right),
        );
    }
}

impl __tree_f33f___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_d746_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_d746_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_1706>::destroy_11eb(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_1711, pair_ef31>::__get_value(__ptr),
        );
        allocator_traits::<allocator_1706>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_d746_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
            >(right),
        );
    }
}

impl __tree_daff___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_c5ae_ptr(this: *mut Self, __ptr: *mut __tree_node_c5ae) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_c5ae_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c5ae>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_c5ae>>::destroy_0883(
            *(*this).__alloc_,
            __tree_node_c5ae::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_c5ae>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_c5ae_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_c5ae>(right),
        );
    }
}

impl __tree_d522 {
    pub unsafe fn erase___tree_const_iterator_2ee8(
        this: *mut Self,
        __p: __tree_const_iterator_2ee8,
    ) -> __tree_iterator_c53f {
        let np = __tree_const_iterator_2ee8::__get_np(&raw const __p);
        let r =
            Self::__Cr___remove_node_pointer_T_9e139::<__Cr___tree_node_c55ed<__value_type_73d7, pair_9589>>(this, np);
        let na = Self::__node_alloc::<allocator_ebb0>(this);
        allocator_traits::<allocator_ebb0>::__Cr_destroy_T_T_372_5806f(
            *na,
            __tree_const_iterator_2ee8::__Cr_op_deref_const_5e1ef(&raw const __p) as *mut pair_9589,
        );
        allocator_traits::<allocator_ebb0>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}
