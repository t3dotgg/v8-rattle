// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::__tree::{
    __tree_Region_ptr_83a4, __tree_Region_ptr_aff2, __tree_const_iterator_Region_ptr_f53d, __tree_string_f36e,
};
use crate::lib::__utility::pair::pair_c790;
use crate::src::base::region_allocator::{
    RegionAllocator_AddressEndOrder, RegionAllocator_Region, RegionAllocator_SizeAddressOrder,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_string {
    pub __tree_: __tree_string_f36e,
}

impl rt::Destroy for set_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_string) { set_string::__Cr_dtor_c3e43(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Region_ptr_AddressEndOrder {
    pub __tree_: __tree_Region_ptr_aff2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Region_ptr_SizeAddressOrder {
    pub __tree_: __tree_Region_ptr_83a4,
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Region_ptr_aff2::ctor(&raw mut (*this).__tree_, rt::zeroed!(RegionAllocator_AddressEndOrder));
    }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Region_ptr_83a4::ctor(&raw mut (*this).__tree_, rt::zeroed!(RegionAllocator_SizeAddressOrder));
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_dtor_c3e43(this: *mut Self) { __tree_string_f36e::__Cr_dtor_4c8de(&raw mut (*this).__tree_); }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Region_ptr_aff2::dtor(&raw mut (*this).__tree_); }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Region_ptr_83a4::dtor(&raw mut (*this).__tree_); }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_aff2::begin(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_Region_ptr_aff2::begin_const(&raw const (*this).__tree_)
    }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_Region_ptr_83a4::begin(&raw const (*this).__tree_)
    }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_aff2::end(&raw mut (*this).__tree_))
    }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_83a4::end(&raw mut (*this).__tree_))
    }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_Region_ptr_aff2::end_const(&raw const (*this).__tree_)
    }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_Region_ptr_83a4::end_const(&raw const (*this).__tree_)
    }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut RegionAllocator_Region) -> pair_c790 {
        pair_c790::new_3ff9(__tree_Region_ptr_aff2::__emplace_unique_Region_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut RegionAllocator_Region) -> pair_c790 {
        pair_c790::new_3ff9(__tree_Region_ptr_83a4::__emplace_unique_Region_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_Region_ptr_f53d,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_aff2::erase(&raw mut (*this).__tree_, __p))
    }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_Region_ptr_f53d,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_83a4::erase(&raw mut (*this).__tree_, __p))
    }

    // set operations:
    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        __k: *const *mut RegionAllocator_Region,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_83a4::find_Region_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound(
        this: *mut Self,
        __k: *const *mut RegionAllocator_Region,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_83a4::__lower_bound_unique_Region_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn upper_bound(
        this: *mut Self,
        __k: *const *mut RegionAllocator_Region,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::new(__tree_Region_ptr_aff2::__upper_bound_unique_Region_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}
