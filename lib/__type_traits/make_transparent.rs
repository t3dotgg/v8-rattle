//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::lib::map::__map_value_compare_string_e632;
use crate::src::base::region_allocator::{RegionAllocator_AddressEndOrder, RegionAllocator_SizeAddressOrder};

pub unsafe fn __as_transparent_string_fcb6(
    __comp: *mut __map_value_compare_string_e632,
) -> *mut __map_value_compare_string_e632 {
    __comp
}

pub unsafe fn __as_transparent_Region_ptr_AddressEndOrder_0(
    __comp: *mut RegionAllocator_AddressEndOrder,
) -> *mut RegionAllocator_AddressEndOrder {
    __comp
}

pub unsafe fn __as_transparent_Region_ptr_SizeAddressOrder_0(
    __comp: *mut RegionAllocator_SizeAddressOrder,
) -> *mut RegionAllocator_SizeAddressOrder {
    __comp
}
