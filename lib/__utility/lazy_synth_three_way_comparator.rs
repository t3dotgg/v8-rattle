//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__functional::operations::less;
use crate::lib::__utility::default_three_way_comparator::{
    __default_three_way_comparator_string_string, __default_three_way_comparator_string_view_string,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::region_allocator::{
    RegionAllocator_AddressEndOrder, RegionAllocator_Region, RegionAllocator_SizeAddressOrder,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_AddressEndOrder_40fc {
    pub __comp_: *const RegionAllocator_AddressEndOrder,
    pub __lhs_: *const *mut RegionAllocator_Region,
    pub __rhs_: *const *mut RegionAllocator_Region,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_SizeAddressOrder_1f28 {
    pub __comp_: *const RegionAllocator_SizeAddressOrder,
    pub __lhs_: *const *mut RegionAllocator_Region,
    pub __rhs_: *const *mut RegionAllocator_Region,
}

impl __lazy_compare_result_AddressEndOrder_40fc {
    #[inline]
    pub unsafe fn new(
        __comp: *const RegionAllocator_AddressEndOrder,
        __lhs: *const *mut RegionAllocator_Region,
        __rhs: *const *mut RegionAllocator_Region,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_SizeAddressOrder_1f28 {
    #[inline]
    pub unsafe fn new(
        __comp: *const RegionAllocator_SizeAddressOrder,
        __lhs: *const *mut RegionAllocator_Region,
        __rhs: *const *mut RegionAllocator_Region,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_AddressEndOrder_40fc {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_SizeAddressOrder_1f28 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_AddressEndOrder_40fc {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_SizeAddressOrder_1f28 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_AddressEndOrder_8c6d {
    pub __comp_: *const RegionAllocator_AddressEndOrder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_SizeAddressOrder_5797 {
    pub __comp_: *const RegionAllocator_SizeAddressOrder,
}

impl __lazy_synth_three_way_comparator_AddressEndOrder_8c6d {
    #[inline]
    pub unsafe fn new(__comp: *const RegionAllocator_AddressEndOrder) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_SizeAddressOrder_5797 {
    #[inline]
    pub unsafe fn new(__comp: *const RegionAllocator_SizeAddressOrder) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_AddressEndOrder_8c6d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut RegionAllocator_Region,
        __rhs: *const *mut RegionAllocator_Region,
    ) -> __lazy_compare_result_AddressEndOrder_40fc {
        __lazy_compare_result_AddressEndOrder_40fc::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_SizeAddressOrder_5797 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut RegionAllocator_Region,
        __rhs: *const *mut RegionAllocator_Region,
    ) -> __lazy_compare_result_SizeAddressOrder_1f28 {
        __lazy_compare_result_SizeAddressOrder_1f28::new((*this).__comp_, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __eager_compare_result {
    pub __res_: i32,
}

impl __eager_compare_result {
    #[inline]
    pub unsafe fn __Cr_new_i32_ea652(__res: i32) -> Self { Self { __res_: __res } }

    #[inline]
    pub unsafe fn __Cr_new_i32_0cfb6(__res: i32) -> Self { Self { __res_: __res } }

    #[inline]
    pub unsafe fn __Cr___less_const_c2864(self) -> bool { self.__res_ < 0 }

    #[inline]
    pub unsafe fn __Cr___less_const_b941e(self) -> bool { self.__res_ < 0 }

    #[inline]
    pub unsafe fn __Cr___greater_const_e12fc(self) -> bool { self.__res_ > 0 }

    #[inline]
    pub unsafe fn __Cr___greater_const_16437(self) -> bool { self.__res_ > 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_string_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_i8_array_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_string_view_string {
    pub _empty: u8,
}

impl __lazy_synth_three_way_comparator_less_string_string {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_a7066(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_view_string {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_ee82f(
        __lhs: *const string,
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_string_string::__Cr_call_string_ref_string_ref_36251(__lhs, __rhs),
        )
    }
}

impl __lazy_synth_three_way_comparator_less_string_view_string {
    #[inline]
    pub unsafe fn call(__lhs: string_view, __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_string_view_string::call(
            __lhs, __rhs,
        ))
    }
}
