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

use crate::copies::lib::istream::{basic_iostream, basic_istream};
use crate::imports::{basic_istringstream_vtt, basic_stringbuf_vtable, basic_stringstream_vtt};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::sstream::{basic_ostringstream, basic_stringbuf, basic_stringstream};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use rt::offset_of;

impl basic_stringbuf {
    #[inline]
    pub unsafe fn construct_with_s_move(this: *mut Self, __s: *mut basic_string<i8>, __wch: u32) {
        basic_streambuf::construct(this as *mut basic_streambuf);
        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).__str, __s);
        (*this).__hm = std::ptr::null_mut::<i8>();
        (*this).__mode = __wch;
        Self::__init_buf_ptrs(this);
    }

    #[inline]
    pub unsafe fn str_mut(ret: *mut basic_string<i8>, this: *mut Self) {
        let view = Self::view(this);
        let pos = if view.empty() {
            0isize
        } else {
            rt::ptr_diff(view.data(), <basic_string<i8>>::data_mut(&raw mut (*this).__str))
        } as usize;
        // In C++23, this is just string_type(std::move(__str_), __pos, __view.size(), __str_.get_allocator());
        // But we need something that works in C++20 also.
        <basic_string<i8>>::construct_with_str(
            ret,
            &raw mut (*this).__str,
            <basic_string<i8>>::get_allocator(&raw const (*this).__str),
        );
        let _result = rt::guard(ret);
        <basic_string<i8>>::resize(ret, pos.wrapping_add(view.size()));
        <basic_string<i8>>::erase_usize(ret, 0, pos);
        Self::__init_buf_ptrs(this);
        core::mem::forget(_result);
    }
}

// Class template basic_istringstream [istringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_istringstream {
    pub vptr: *const rt::Table,
    pub __gc: isize,
    pub __sb: basic_stringbuf,
    pub base: basic_ios,
}

impl basic_istringstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_istringstream_vtt.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_stringbuf::destroy(&raw mut (*this).__sb);
        basic_istream::destroy_base(this as *mut basic_istream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __s: *const basic_string<i8>, __wch: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base(this, basic_istringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_istream::construct_base(
            this as *mut basic_istream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_stringbuf::construct_with_s(&raw mut (*this).__sb, __s, __wch | ios_base::IN);
    }
}

impl rt::Destroy for basic_istringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_istringstream) { basic_istringstream::destroy(this) }
}

impl basic_ostringstream {
    #[inline]
    pub unsafe fn str_mut(ret: *mut basic_string<i8>, this: *mut Self) {
        basic_stringbuf::str_mut(ret, &raw mut (*this).__sb);
    }

    #[inline]
    pub unsafe fn view(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_stringbuf::view(&raw const (*this).__sb)
    }
}

impl basic_stringstream {
    #[inline]
    pub unsafe fn construct_with_s_move(this: *mut Self, __s: *mut basic_string<i8>, __wch: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base_with_s_move(this, basic_stringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_with_s_move(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *mut basic_string<i8>,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        basic_iostream::construct_base(
            this as *mut basic_iostream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        basic_stringbuf::construct_with_s_move(&raw mut (*this).__sb, __s, __wch);
    }
}
