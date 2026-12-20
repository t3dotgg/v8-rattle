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

use std::ptr;
use crate::copies::lib::istream::{iostream, istream};
use crate::imports::{basic_istringstream_vtt, basic_stringbuf_vtable, basic_stringstream_vtt};
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::{ostringstream, stringbuf, stringstream};
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use rt::offset_of;

impl stringbuf {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, __s: *mut string, __wch: u32) {
        streambuf::construct(this as *mut streambuf);
        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        (*this).__str = string::new_move(__s);
        (*this).__hm = ptr::null_mut();
        (*this).__mode = __wch;
        Self::__init_buf_ptrs(this);
    }

    #[inline]
    pub unsafe fn str_move(ret: *mut string, this: *mut Self) {
        let view = Self::view(this);
        let pos =
            if view.empty() { 0isize } else { rt::ptr_diff(view.data(), string::data_mut_i8(&raw mut (*this).__str)) }
                as usize;
        // In C++23, this is just string_type(std::move(__str_), __pos, __view.size(), __str_.get_allocator());
        // But we need something that works in C++20 also.
        *ret = string::with_str(&raw mut (*this).__str, string::get_allocator(&raw const (*this).__str));
        let _result = rt::guard(ret);
        string::resize(ret, pos.wrapping_add(view.size()));
        string::erase_usize(ret, 0, pos);
        Self::__init_buf_ptrs(this);
        core::mem::forget(_result);
    }
}

// Class template basic_istringstream [istringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istringstream {
    pub vptr: *const rt::Table,
    pub __gc: isize,
    pub __sb: stringbuf,
    pub base: ios,
}

impl istringstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_istringstream_vtt.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::destroy(&raw mut (*this).__sb);
        istream::destroy_base(this as *mut istream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __s: *const string, __wch: u32) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base_copy(this, basic_istringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_copy(this: *mut Self, vtt: *const *const rt::Table, __s: *const string, __wch: u32) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        istream::construct_base(this as *mut istream, vtt.add(1), &raw mut (*this).__sb as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::construct_with_value_copy(&raw mut (*this).__sb, __s, __wch | ios_base::IN);
    }
}

impl rt::Destroy for istringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut istringstream) { istringstream::destroy(this) }
}

impl ostringstream {
    #[inline]
    pub unsafe fn str_move(ret: *mut string, this: *mut Self) { stringbuf::str_move(ret, &raw mut (*this).__sb); }

    #[inline]
    pub unsafe fn view(this: *const Self) -> string_view { stringbuf::view(&raw const (*this).__sb) }
}

impl stringstream {
    #[inline]
    pub unsafe fn construct_with_string(this: *mut Self, __s: *mut string, __wch: u32) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base_with_string(this, basic_stringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_with_string(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *mut string,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        iostream::construct_base(this as *mut iostream, vtt.add(1), &raw mut (*this).__sb as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::construct_with_value(&raw mut (*this).__sb, __s, __wch);
    }
}
