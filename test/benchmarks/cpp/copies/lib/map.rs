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

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__tree::{
    __tree_28bb, __tree_2d39, __tree_4626, __tree_b5b3, __tree_const_iterator_f38d, __tree_e2ee, __tree_iterator_a382,
    __tree_iterator_c21f, __tree_iterator_d769,
};
use crate::lib::__utility::pair::{pair_52eb, pair_ad47, pair_b505};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::map::{
    UserCounters, __map_const_iterator, map_c042, map_i32_PerFamilyRunReports, map_string_CounterStat,
    map_string_string,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

impl rt::Destroy for map_i32_PerFamilyRunReports {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_PerFamilyRunReports) { map_i32_PerFamilyRunReports::__Cr_dtor_2a53d(this) }
}

impl rt::Destroy for map_string_CounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_CounterStat) { map_string_CounterStat::__Cr_dtor_415eb(this) }
}

impl UserCounters {
    #[inline]
    pub unsafe fn ctor_UserCounters_ref(this: *mut Self, __m: *const Self) {
        __tree_b5b3::ctor___tree_b5b3_ref(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_UserCounters_ref_52a0f(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_b5b3::__Cr_op_assign___tree_b5b3_ref_d0129(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_UserCounters_ref_bd135(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_b5b3::__Cr_op_assign___tree_b5b3_ref_b050a(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_find_i8_array_less_string_0_i8_array_ref_const_1404_0d122(
        this: *const Self,
        __k: *const [i8; 17],
    ) -> __map_const_iterator<__tree_const_iterator_f38d> {
        __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_new_T_dfe2f(
            __tree_b5b3::__Cr_find_i8_array_i8_array_ref_const_1267_11089(&raw const (*this).__tree_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_string_ref_d70c5(this: *mut Self, __k: *const basic_string<i8>) -> *mut Counter {
        &raw mut (*__tree_iterator_d769::__Cr_op_arrow_const_e5f95(
            &__tree_b5b3::__emplace_unique_d396(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_c042 {
    #[inline]
    pub unsafe fn __Cr_dtor_6bd81(this: *mut Self) { __tree_28bb::__Cr_dtor_fcf28(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_02f1(
        this: *mut Self,
        __args: *mut *mut WrapperTypeInfo,
        __args_2: *mut Global<ObjectTemplate>,
    ) -> pair_52eb {
        pair_52eb::__Cr_new_T_185_7f1c3(__tree_28bb::__emplace_unique_495c(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_i32_PerFamilyRunReports {
    #[inline]
    pub unsafe fn __Cr_dtor_2a53d(this: *mut Self) { __tree_e2ee::__Cr_dtor_e715b(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_d650d(this: *mut Self, __k: *const i32) -> usize {
        __tree_e2ee::__Cr___erase_unique_i32_i32_ref_2222_51c0c(&raw mut (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_i32_ref_cdb60(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut BenchmarkReporter_PerFamilyRunReports {
        &raw mut (*__tree_iterator_a382::__Cr_op_arrow_const_e5f95(
            &__tree_e2ee::__emplace_unique_4e4b(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_CounterStat {
    #[inline]
    pub unsafe fn __Cr_dtor_415eb(this: *mut Self) { __tree_4626::__Cr_dtor_a93c3(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_string_ref_CounterStat(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut ComputeStats_CounterStat,
    ) -> pair_ad47 {
        pair_ad47::__Cr_new_T_185_7f1c3(__tree_4626::__emplace_unique_string_ref_CounterStat(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    pub unsafe fn __Cr_op_index_string_ref_2fe07(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut ComputeStats_CounterStat {
        &raw mut (*__tree_iterator_c21f::__Cr_op_arrow_const_e5f95(
            &__tree_4626::__emplace_unique_149b(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_string_ref_string_ref_string_ref_1185_0cf50(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *const basic_string<i8>,
    ) -> pair_b505 {
        pair_b505::__Cr_new_T_185_7f1c3(
            __tree_2d39::__Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_14c6f(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn emplace_string_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> pair_b505 {
        pair_b505::__Cr_new_T_185_7f1c3(__tree_2d39::__emplace_unique_string_string(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}
