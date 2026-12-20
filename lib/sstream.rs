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
use crate::copies::lib::istream::iostream;
use crate::imports::{basic_ostringstream_vtt, basic_stringbuf_vtable, basic_stringstream_vtt};
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::ostream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use rt::offset_of;

// Class template basic_stringbuf [stringbuf]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stringbuf {
    pub base: streambuf,
    pub __str: string,
    pub __hm: *mut i8,
    pub __mode: u32,
}

impl stringbuf {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        string::destroy(&raw mut (*this).__str);
        streambuf::destroy(this as *mut streambuf);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __wch: u32) {
        streambuf::construct(this as *mut streambuf);

        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        (*this).__str = string::new();

        (*this).__hm = ptr::null_mut();
        (*this).__mode = __wch;
        // it is implementation-defined whether we initialize eback() & friends to nullptr, and libc++ doesn't
        Self::__init_buf_ptrs(this);
    }

    #[inline]
    pub unsafe fn construct_with_value_copy(this: *mut Self, __s: *const string, __wch: u32) {
        streambuf::construct(this as *mut streambuf);

        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        (*this).__str = string::with_i8(string::get_allocator(__s));

        (*this).__hm = ptr::null_mut();
        (*this).__mode = __wch;
        Self::str_with_string_copy(this, __s);
    }

    #[inline]
    pub unsafe fn str(ret: *mut string, this: *const Self) {
        Self::str_with_sa(ret, this, &string::get_allocator(&raw const (*this).__str));
    }

    #[inline]
    pub unsafe fn str_with_sa(ret: *mut string, this: *const Self, __sa: *const allocator<i8>) {
        *ret = string::with_string_view(Self::view(this), *__sa);
    }

    #[inline]
    pub unsafe fn str_with_string_copy(this: *mut Self, __s: *const string) {
        string::assign_str_str_2(&raw mut (*this).__str, __s);
        Self::__init_buf_ptrs(this);
    }

    pub unsafe fn __init_buf_ptrs(this: *mut Self) {
        (*this).__hm = ptr::null_mut();
        let data: *mut i8 = string::data_mut_i8(&raw mut (*this).__str);
        let mut sz: usize = string::size(&raw const (*this).__str);
        if ((*this).__mode & ios_base::IN) != 0 {
            (*this).__hm = data.add(sz);
            streambuf::setg(this as *mut streambuf, data, data, (*this).__hm);
        }
        if ((*this).__mode & ios_base::OUT) != 0 {
            (*this).__hm = data.add(sz);
            string::resize(&raw mut (*this).__str, string::capacity::<{ string::MIN_CAP }>(&raw const (*this).__str));
            streambuf::setp(this as *mut streambuf, data, data.add(string::size(&raw const (*this).__str)));
            if ((*this).__mode & (ios_base::APP | ios_base::ATE)) != 0 {
                while sz > 2147483647 {
                    streambuf::pbump(this as *mut streambuf, i32::MAX);
                    sz -= 2147483647;
                }
                if sz > 0 {
                    streambuf::pbump(this as *mut streambuf, sz as i32);
                }
            }
        }
    }

    pub unsafe fn view(this: *const Self) -> string_view {
        if ((*this).__mode & ios_base::OUT) != 0 {
            if (*(this as *mut Self)).__hm < streambuf::pptr(this as *const streambuf) {
                (*(this as *mut Self)).__hm = streambuf::pptr(this as *const streambuf);
            }
            return string_view::with_begin(streambuf::pbase(this as *const streambuf), (*(this as *mut Self)).__hm);
        } else if ((*this).__mode & ios_base::IN) != 0 {
            return string_view::with_begin(
                streambuf::eback(this as *const streambuf),
                streambuf::egptr(this as *const streambuf),
            );
        }
        string_view::new()
    }
}

impl rt::Destroy for stringbuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut stringbuf) { stringbuf::destroy(this) }
}

// Class template basic_ostringstream [ostringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostringstream {
    pub vptr: *const rt::Table,
    pub __sb: stringbuf,
    pub base: ios,
}

impl ostringstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_ostringstream_vtt.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::destroy(&raw mut (*this).__sb);
        ostream::destroy_base(this as *mut ostream, vtt.add(1));
    }

    /// [ostringstream.cons] Constructors:
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::construct_base(this, basic_ostringstream_vtt.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::construct_base_with_sb(this as *mut ostream, vtt.add(1), &raw mut (*this).__sb as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::construct(&raw mut (*this).__sb, ios_base::OUT);
    }

    #[inline]
    pub unsafe fn str(ret: *mut string, this: *const Self) { stringbuf::str(ret, &raw const (*this).__sb); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstringstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut ostringstream),
    pub delete: unsafe extern "C" fn(*mut ostringstream),
}

impl rt::Destroy for ostringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut ostringstream) { ostringstream::destroy(this) }
}

// Class template basic_stringstream [stringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stringstream {
    pub vptr: *const rt::Table,
    pub __gc: isize,
    pub vptr_16: *const rt::Table,
    pub __sb: stringbuf,
    pub base: ios,
}

impl stringstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_stringstream_vtt.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::destroy(&raw mut (*this).__sb);
        iostream::destroy_base(this as *mut iostream, vtt.add(1));
    }

    /// [stringstream.cons] constructors
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::construct_base(this, basic_stringstream_vtt.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        iostream::construct_base(this as *mut iostream, vtt.add(1), &raw mut (*this).__sb as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::construct(&raw mut (*this).__sb, ios_base::IN | ios_base::OUT);
    }

    #[inline]
    pub unsafe fn construct_with_string_copy(this: *mut Self, __s: *const string, __wch: u32) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::construct_base_with_string_copy(this, basic_stringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_with_string_copy(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const string,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        iostream::construct_base(this as *mut iostream, vtt.add(1), &raw mut (*this).__sb as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::construct_with_value_copy(&raw mut (*this).__sb, __s, __wch);
    }

    #[inline]
    pub unsafe fn str(ret: *mut string, this: *const Self) { stringbuf::str(ret, &raw const (*this).__sb); }
}

impl rt::Destroy for stringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut stringstream) { stringstream::destroy(this) }
}
