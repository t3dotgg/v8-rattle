// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/sstream

use crate::imports::{istringstream_VTT, stringbuf_VTABLE, stringstream_VTT};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{iostream, istream};
use crate::lib::sstream::{ostringstream, stringbuf, stringstream};
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use rt::offset_of;

impl stringbuf {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_u32_2a4f2(this: *mut Self, __s: *mut basic_string<i8>, __wch: u32) {
        streambuf::ctor(this as *mut streambuf);
        (*this).base.vptr = (stringbuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).__str_, __s);
        (*this).__hm_ = std::ptr::null_mut::<i8>();
        (*this).__mode_ = __wch;
        Self::__init_buf_ptrs(this);
    }

    #[inline]
    pub unsafe fn str_(ret: *mut basic_string<i8>, this: *mut Self) {
        let view = Self::view(this);
        let pos = if view.empty() {
            0isize
        } else {
            rt::ptr_diff(view.data(), <basic_string<i8>>::__Cr_data_2ff9e(&raw mut (*this).__str_))
        } as usize;
        // In C++23, this is just string_type(std::move(__str_), __pos, __view.size(), __str_.get_allocator());
        // But we need something that works in C++20 also.
        <basic_string<i8>>::ctor_string_ref_allocator_i8_ref(
            ret,
            &raw mut (*this).__str_,
            <basic_string<i8>>::get_allocator(&raw const (*this).__str_),
        );
        let _result = rt::guard(ret);
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(ret, pos.wrapping_add(view.size()));
        <basic_string<i8>>::erase_usize(ret, 0, pos);
        Self::__init_buf_ptrs(this);
        core::mem::forget(_result);
    }
}

// Class template basic_istringstream [istringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istringstream {
    pub vptr: *const rt::Table,
    pub __gc_: isize,
    pub __sb_: stringbuf,
    pub base: ios,
}

impl rt::Destroy for istringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut istringstream) { istringstream::dtor(this) }
}

impl istringstream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, istringstream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::dtor(&raw mut (*this).__sb_);
        istream::dtor_base(this as *mut istream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_u32_1dc80(this: *mut Self, __s: *const basic_string<i8>, __wch: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::__Cr_ctor_base_string_ref_u32_16935(this, istringstream_VTT.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_base_string_ref_u32_16935(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        istream::ctor_base(this as *mut istream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::__Cr_ctor_string_ref_u32_c9bd1(&raw mut (*this).__sb_, __s, __wch | ios_base::in_);
    }
}

impl ostringstream {
    #[inline]
    pub unsafe fn str_(ret: *mut basic_string<i8>, this: *mut Self) { stringbuf::str_(ret, &raw mut (*this).__sb_); }

    #[inline]
    pub unsafe fn view(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        stringbuf::view(&raw const (*this).__sb_)
    }
}

impl stringstream {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_u32_119fb(this: *mut Self, __s: *mut basic_string<i8>, __wch: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::__Cr_ctor_base_string_ref_u32_f11db(this, stringstream_VTT.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_base_string_ref_u32_f11db(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *mut basic_string<i8>,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        iostream::ctor_base(this as *mut iostream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::__Cr_ctor_string_ref_u32_2a4f2(&raw mut (*this).__sb_, __s, __wch);
    }
}
