// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::__memory::unique_ptr::unique_ptr___thread_struct;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    __Cr___tuple_leaf_1_fn_0_f154c, __Cr___tuple_leaf_ee905, __Cr_tuple_91ea_091ea, __forward_args,
    __tuple_leaf_0_const_MatcherBase_string_ptr_0, __tuple_leaf_1_const_EqMatcher_string_ptr_0, tuple_b790, tuple_c185,
    tuple_cdeb, tuple_df19,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, MatcherBase, MatcherBase_string_ref, MatcherBase_string_view, MatcherBase_string_view_ref,
};
use crate::third_party::wasm_api::wasm::{Engine, Shared_Module};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_b25c {
    pub base___tuple_leaf_0_unique_ptr___thread_struct_0: __Cr___tuple_leaf_ee905<0, unique_ptr___thread_struct>,
    pub base___tuple_leaf_1_fn_0: __Cr___tuple_leaf_1_fn_0_f154c,
    pub base___tuple_leaf_2_Engine_ptr_0: __Cr___tuple_leaf_ee905<2, *mut Engine>,
    pub base___tuple_leaf_3_Shared_Module_ptr_0: __Cr___tuple_leaf_ee905<3, *mut Shared_Module>,
    pub base___tuple_leaf_4_mutex_ptr_0: __Cr___tuple_leaf_ee905<4, *mut mutex>,
    pub base___tuple_leaf_5_i32_0: __Cr___tuple_leaf_ee905<5, i32>,
}

impl __tuple_impl_b25c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_dtor_005ec(
            this as *mut __Cr___tuple_leaf_ee905<0, unique_ptr___thread_struct>,
        );
    }

    #[inline]
    pub unsafe fn new_16df(
        p1: __forward_args,
        __args: *mut unique_ptr___thread_struct,
        __args_3: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
        __args_4: *mut *mut Engine,
        __args_5: *mut *mut Shared_Module,
        __args_6: *mut *mut mutex,
        __args_7: *mut i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_unique_ptr___thread_struct_0:
                __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_new_T_373_64b31(__args),
            base___tuple_leaf_1_fn_0: __Cr___tuple_leaf_1_fn_0_f154c::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Engine_ptr_0: __Cr___tuple_leaf_ee905::<2, *mut Engine>::__Cr_new_T_373_ff57d(
                *__args_4,
            ),
            base___tuple_leaf_3_Shared_Module_ptr_0:
                __Cr___tuple_leaf_ee905::<3, *mut Shared_Module>::__Cr_new_T_373_ff57d(*__args_5),
            base___tuple_leaf_4_mutex_ptr_0: __Cr___tuple_leaf_ee905::<4, *mut mutex>::__Cr_new_T_373_ff57d(*__args_6),
            base___tuple_leaf_5_i32_0: __Cr___tuple_leaf_ee905::<5, i32>::__Cr_new_T_373_ff57d(*__args_7),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_1510 {
    pub base___tuple_leaf_0_7eaf: __Cr___tuple_leaf_ee905<0, *const MatcherBase_string_ref>,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_4509 {
    pub base___tuple_leaf_0_d8d8: __Cr___tuple_leaf_ee905<0, *const MatcherBase_string_view_ref>,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_5a94 {
    pub base___tuple_leaf_0_const_MatcherBase_string_ptr_0: __tuple_leaf_0_const_MatcherBase_string_ptr_0,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_05a4 {
    pub base___tuple_leaf_0_de3f: __Cr___tuple_leaf_ee905<0, *const MatcherBase_string_view>,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

impl __tuple_impl_1510 {
    #[inline]
    pub unsafe fn new_ed4d(
        p1: __forward_args,
        __args: *const MatcherBase_string_ref,
        __args_3: *const EqMatcher<basic_string<i8>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_7eaf: __Cr___tuple_leaf_ee905::<0, *const MatcherBase_string_ref>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_4509 {
    #[inline]
    pub unsafe fn new_2903(
        p1: __forward_args,
        __args: *const MatcherBase_string_view_ref,
        __args_3: *const EqMatcher<basic_string<i8>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_d8d8:
                __Cr___tuple_leaf_ee905::<0, *const MatcherBase_string_view_ref>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_5a94 {
    #[inline]
    pub unsafe fn new_dc3f(
        p1: __forward_args,
        __args: *const MatcherBase<basic_string<i8>>,
        __args_3: *const EqMatcher<basic_string<i8>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_MatcherBase_string_ptr_0:
                __tuple_leaf_0_const_MatcherBase_string_ptr_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_05a4 {
    #[inline]
    pub unsafe fn new_a5e2(
        p1: __forward_args,
        __args: *const MatcherBase_string_view,
        __args_3: *const EqMatcher<basic_string<i8>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_de3f:
                __Cr___tuple_leaf_ee905::<0, *const MatcherBase_string_view>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl tuple_b790 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tuple_impl_b25c::dtor(&raw mut (*this).__base_); }

    #[inline]
    pub unsafe fn new_1777(
        __u: *mut unique_ptr___thread_struct,
        __u_2: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
        __u_3: *mut *mut Engine,
        __u_4: *mut *mut Shared_Module,
        __u_5: *mut *mut mutex,
        __u_6: *mut i32,
    ) -> Self {
        Self {
            __base_: __tuple_impl_b25c::new_16df(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4, __u_5, __u_6),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_c185 {
    #[inline]
    pub unsafe fn new_9678(__u: *const MatcherBase_string_ref, __u_2: *const EqMatcher<basic_string<i8>>) -> Self {
        Self {
            __base_: __tuple_impl_1510::new_ed4d(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr_tuple_91ea_091ea {
    #[inline]
    pub unsafe fn new_f464(__u: *const MatcherBase_string_view_ref, __u_2: *const EqMatcher<basic_string<i8>>) -> Self {
        Self {
            __base_: __tuple_impl_4509::new_2903(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_cdeb {
    #[inline]
    pub unsafe fn new_55f4(
        __u: *const MatcherBase<basic_string<i8>>,
        __u_2: *const EqMatcher<basic_string<i8>>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_5a94::new_dc3f(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_df19 {
    #[inline]
    pub unsafe fn new_2b59(__u: *const MatcherBase_string_view, __u_2: *const EqMatcher<basic_string<i8>>) -> Self {
        Self {
            __base_: __tuple_impl_05a4::new_a5e2(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

// get

#[inline]
pub unsafe fn get_0_5477(__t: *mut tuple_b790) -> *mut unique_ptr___thread_struct {
    __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_0_unique_ptr___thread_struct_0,
    )
}

#[inline]
pub unsafe fn get_1_92bd(
    __t: *mut tuple_b790,
) -> *mut Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)> {
    __Cr___tuple_leaf_1_fn_0_f154c::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_fn_0)
}

#[inline]
pub unsafe fn get_2_fa24(__t: *mut tuple_b790) -> *mut *mut Engine {
    __Cr___tuple_leaf_ee905::<2, *mut Engine>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_Engine_ptr_0)
}

#[inline]
pub unsafe fn get_3_f455(__t: *mut tuple_b790) -> *mut *mut Shared_Module {
    __Cr___tuple_leaf_ee905::<3, *mut Shared_Module>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_3_Shared_Module_ptr_0,
    )
}

#[inline]
pub unsafe fn get_4_6b62(__t: *mut tuple_b790) -> *mut *mut mutex {
    __Cr___tuple_leaf_ee905::<4, *mut mutex>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_4_mutex_ptr_0)
}

#[inline]
pub unsafe fn get_5_509e(__t: *mut tuple_b790) -> *mut i32 {
    __Cr___tuple_leaf_ee905::<5, i32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_5_i32_0)
}

#[inline]
pub unsafe fn get_0_7900(__t: *mut tuple_c185) -> *mut *const MatcherBase_string_ref {
    __Cr___tuple_leaf_ee905::<0, *const MatcherBase_string_ref>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_0_7eaf,
    )
}

#[inline]
pub unsafe fn get_0_f89d(__t: *mut __Cr_tuple_91ea_091ea) -> *mut *const MatcherBase_string_view_ref {
    __Cr___tuple_leaf_ee905::<0, *const MatcherBase_string_view_ref>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_0_d8d8,
    )
}

#[inline]
pub unsafe fn get_0_5466(__t: *mut tuple_cdeb) -> *mut *const MatcherBase<basic_string<i8>> {
    __tuple_leaf_0_const_MatcherBase_string_ptr_0::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_0_const_MatcherBase_string_ptr_0,
    )
}

#[inline]
pub unsafe fn get_0_5d6f(__t: *mut tuple_df19) -> *mut *const MatcherBase_string_view {
    __Cr___tuple_leaf_ee905::<0, *const MatcherBase_string_view>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_0_de3f,
    )
}

#[inline]
pub unsafe fn make_tuple_4bc2(
    __t: *const MatcherBase_string_ref,
    __t_2: *const EqMatcher<basic_string<i8>>,
) -> tuple_c185 {
    tuple_c185::new_9678(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_fecf(
    __t: *const MatcherBase_string_view_ref,
    __t_2: *const EqMatcher<basic_string<i8>>,
) -> __Cr_tuple_91ea_091ea {
    __Cr_tuple_91ea_091ea::new_f464(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_c96f(
    __t: *const MatcherBase<basic_string<i8>>,
    __t_2: *const EqMatcher<basic_string<i8>>,
) -> tuple_cdeb {
    tuple_cdeb::new_55f4(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_36b8(
    __t: *const MatcherBase_string_view,
    __t_2: *const EqMatcher<basic_string<i8>>,
) -> tuple_df19 {
    tuple_df19::new_2b59(__t, __t_2)
}
