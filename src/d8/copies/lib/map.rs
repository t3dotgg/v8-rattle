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

use crate::include::v8_isolate::Isolate;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_CachedData;
use crate::lib::__tree::{
    __tree_2746, __tree_32b9, __tree_bcbe, __tree_const_iterator_05fa, __tree_const_iterator_2ee8, __tree_d522,
    __tree_daff, __tree_f33f, __tree_iterator_538c, __tree_iterator_9024, __tree_iterator_c53f, __tree_iterator_ce59,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_9a70,
};
use crate::lib::__utility::pair::{
    pair_Global_Context_Global_Function, pair_Global_Function_Global_Context, pair_c261, pair_const_string_i32,
    pair_ef31, pair_f087,
};
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::map::{
    __lazy_synth_three_way_comparator_a463, __map_const_iterator, __map_iterator, map_16a7, map_6c33,
    map_Isolate_ptr_32c4, map_fd8b, map_string_TimeTicks, map_u32_u32,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::d8::Worker;

impl __lazy_synth_three_way_comparator_a463 {
    #[inline]
    pub unsafe fn call_shared_ptr_Worker_ref(
        this: *const Self,
        __lhs: shared_ptr<Worker>,
        __rhs: *const pair_ef31,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_9a70::__Cr_call_T_T_0154b(__lhs, (*__rhs).first)
    }
}

impl rt::Destroy for map_6c33 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_6c33) { map_6c33::__Cr_dtor_eff38(this) }
}

impl rt::Destroy for map_Isolate_ptr_32c4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_Isolate_ptr_32c4) { map_Isolate_ptr_32c4::__Cr_dtor_4b3ae(this) }
}

impl map_6c33 {
    #[inline]
    pub unsafe fn __Cr_dtor_eff38(this: *mut Self) { __tree_2746::__Cr_dtor_6f993(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn __Cr_clear_aaa08(this: *mut Self) { __tree_2746::__Cr_clear_f8af1(&raw mut (*this).__tree_); }

    pub unsafe fn op_index_pair_string_ScriptType_ref(
        this: *mut Self,
        __k: *const pair_const_string_i32,
    ) -> *mut unique_ptr_CachedData {
        &raw mut (*__tree_iterator_9024::__Cr_op_arrow_const_e5f95(
            &__tree_2746::__emplace_unique_3f45(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const pair_const_string_i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_fd8b {
    #[inline]
    pub unsafe fn __Cr_dtor_6d019(this: *mut Self) { __tree_f33f::__Cr_dtor_18ddc(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_713c(
        this: *mut Self,
        __args: *const shared_ptr<Worker>,
        __args_2: *mut pair_Global_Context_Global_Function,
    ) -> pair_c261 {
        pair_c261::__Cr_new_T_185_7f1c3(__tree_f33f::__emplace_unique_5f97(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn erase_shared_ptr_Worker_ref(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        __tree_f33f::__Cr___erase_unique_shared_ptr_Worker_shared_ptr_Worker_ref_2222_ae4f0(
            &raw mut (*this).__tree_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn find_shared_ptr_Worker_ref(
        this: *const Self,
        __k: *const shared_ptr<Worker>,
    ) -> __map_const_iterator<__tree_const_iterator_05fa> {
        __map_const_iterator::<__tree_const_iterator_05fa>::__Cr_new_T_dfe2f(
            __tree_f33f::__Cr_find_shared_ptr_Worker_shared_ptr_Worker_ref_const_1267_94258(
                &raw const (*this).__tree_,
                __k,
            ),
        )
    }
}

impl map_Isolate_ptr_32c4 {
    #[inline]
    pub unsafe fn __Cr_dtor_4b3ae(this: *mut Self) { __tree_daff::__Cr_dtor_358a6(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase_Isolate_ptr_ref(this: *mut Self, __k: *const *mut Isolate) -> usize {
        __tree_daff::__erase_unique_Isolate_ptr(&raw mut (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_Isolate_ptr_ref_ca0cf(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> *mut pair_Global_Function_Global_Context {
        &raw mut (*__tree_iterator_538c::__Cr_op_arrow_const_e5f95(
            &__tree_daff::__emplace_unique_a8d5(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Isolate>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_TimeTicks {
    #[inline]
    pub unsafe fn try_emplace_TimeTicks(
        this: *mut Self,
        __k: *const basic_string<i8>,
        __args: *mut TimeTicks,
    ) -> pair_f087 {
        pair_f087::__Cr_new_T_185_7f1c3(__tree_bcbe::__emplace_unique_3025(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut TimeTicks>(__args),
        ))
    }
}

impl map_16a7 {
    #[inline]
    pub unsafe fn erase___map_iterator_fbf0(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_c53f>,
    ) -> __map_iterator<__tree_iterator_c53f> {
        __map_iterator::<__tree_iterator_c53f>::new_T(__tree_d522::erase___tree_const_iterator_2ee8(
            &raw mut (*this).__tree_,
            __tree_const_iterator_2ee8::__Cr_new_T_f762f(__p.__i_),
        ))
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn upper_bound_u32_ref(this: *mut Self, __k: *const u32) -> __map_iterator<__tree_iterator_ce59> {
        __map_iterator::<__tree_iterator_ce59>::new_T(__tree_32b9::__upper_bound_unique_u32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    pub unsafe fn __Cr_op_index_u32_ref_c1333(this: *mut Self, __k: *mut u32) -> *mut u32 {
        &raw mut (*__tree_iterator_ce59::__Cr_op_arrow_const_c6c03(
            &__tree_32b9::__emplace_unique_257a(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
