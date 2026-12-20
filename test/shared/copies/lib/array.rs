// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::lib::__utility::empty::__empty;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::lib::array::{array_i8_11, array_i8_13, array_i8_21, array_i8_24, array_i8_35, array_i8_40};
use crate::src::handles::handles::DirectHandle_Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_131 {
    pub __elems_: [i8; 131],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_19 {
    pub __elems_: [i8; 19],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_45 {
    pub __elems_: [i8; 45],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_512 {
    pub __elems_: [i8; 512],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_67 {
    pub __elems_: [i8; 67],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_2 {
    pub __elems_: [MachineType; 2],
}

impl array_i8_11 {
    // iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_131 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_13 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_19 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_21 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_24 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_35 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_40 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_45 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_67 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_i8_11 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(11))
    }
}

impl array_i8_131 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(131))
    }
}

impl array_i8_13 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(13))
    }
}

impl array_i8_19 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(19))
    }
}

impl array_i8_21 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(21))
    }
}

impl array_i8_24 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(24))
    }
}

impl array_i8_35 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(35))
    }
}

impl array_i8_40 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(40))
    }
}

impl array_i8_45 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(45))
    }
}

impl array_i8_67 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this).add(67))
    }
}

impl array_MachineType_2 {
    // capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 2 }
}

impl array_i8_11 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_131 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_13 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_19 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_21 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_35 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_40 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_45 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_512 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_67 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_MachineType_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Object_0 {
    pub __elems_: [__empty; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_0 {
    pub __elems_: [__empty; 2],
}

impl array_DirectHandle_Object_0 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle_Object { std::ptr::null_mut::<DirectHandle_Object>() }
}

impl array_MachineType_0 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { std::ptr::null_mut::<MachineType>() }
}

impl array_DirectHandle_Object_0 {
    // capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl array_MachineType_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}
