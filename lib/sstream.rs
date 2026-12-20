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

use crate::copies::lib::istream::basic_iostream;
use crate::imports::{basic_ostringstream_vtt, basic_stringbuf_vtable, basic_stringstream_vtt};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::basic_ostream;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use rt::offset_of;

// Class template basic_stringbuf [stringbuf]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_stringbuf {
    pub base: basic_streambuf,
    pub __str: basic_string<i8>,
    pub __hm: *mut i8,
    pub __mode: u32,
}

impl basic_stringbuf {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).__str);
        basic_streambuf::destroy(this as *mut basic_streambuf);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __wch: u32) {
        basic_streambuf::construct(this as *mut basic_streambuf);

        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::construct(&raw mut (*this).__str);

        (*this).__hm = std::ptr::null_mut::<i8>();
        (*this).__mode = __wch;
        // it is implementation-defined whether we initialize eback() & friends to nullptr, and libc++ doesn't
        Self::__init_buf_ptrs(this);
    }

    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, __s: *const basic_string<i8>, __wch: u32) {
        basic_streambuf::construct(this as *mut basic_streambuf);

        (*this).base.vptr = (basic_stringbuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::construct_with_a(&raw mut (*this).__str, <basic_string<i8>>::get_allocator(__s));

        (*this).__hm = std::ptr::null_mut::<i8>();
        (*this).__mode = __wch;
        Self::str_with_s(this, __s);
    }

    #[inline]
    pub unsafe fn str(ret: *mut basic_string<i8>, this: *const Self) {
        Self::str_with_sa(ret, this, &<basic_string<i8>>::get_allocator(&raw const (*this).__str));
    }

    #[inline]
    pub unsafe fn str_with_sa(ret: *mut basic_string<i8>, this: *const Self, __sa: *const allocator<i8>) {
        <basic_string<i8>>::construct_with_t(ret, Self::view(this), *__sa);
    }

    #[inline]
    pub unsafe fn str_with_s(this: *mut Self, __s: *const basic_string<i8>) {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).__str, __s);
        Self::__init_buf_ptrs(this);
    }

    pub unsafe fn __init_buf_ptrs(this: *mut Self) {
        (*this).__hm = std::ptr::null_mut::<i8>();
        let data: *mut i8 = <basic_string<i8>>::data_mut(&raw mut (*this).__str);
        let mut sz: usize = <basic_string<i8>>::size(&raw const (*this).__str);
        if ((*this).__mode & ios_base::IN) != 0 {
            (*this).__hm = data.add(sz);
            basic_streambuf::setg(this as *mut basic_streambuf, data, data, (*this).__hm);
        }
        if ((*this).__mode & ios_base::OUT) != 0 {
            (*this).__hm = data.add(sz);
            <basic_string<i8>>::resize(
                &raw mut (*this).__str,
                <basic_string<i8>>::capacity::<{ <basic_string<i8>>::MIN_CAP }>(&raw const (*this).__str),
            );
            basic_streambuf::setp(
                this as *mut basic_streambuf,
                data,
                data.add(<basic_string<i8>>::size(&raw const (*this).__str)),
            );
            if ((*this).__mode & (ios_base::APP | ios_base::ATE)) != 0 {
                while sz > 2147483647 {
                    basic_streambuf::pbump(this as *mut basic_streambuf, i32::MAX);
                    sz -= 2147483647;
                }
                if sz > 0 {
                    basic_streambuf::pbump(this as *mut basic_streambuf, sz as i32);
                }
            }
        }
    }

    pub unsafe fn view(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        if ((*this).__mode & ios_base::OUT) != 0 {
            if (*(this as *mut Self)).__hm < basic_streambuf::pptr(this as *const basic_streambuf) {
                (*(this as *mut Self)).__hm = basic_streambuf::pptr(this as *const basic_streambuf);
            }
            return basic_string_view::with_begin(
                basic_streambuf::pbase(this as *const basic_streambuf),
                (*(this as *mut Self)).__hm,
            );
        } else if ((*this).__mode & ios_base::IN) != 0 {
            return basic_string_view::with_begin(
                basic_streambuf::eback(this as *const basic_streambuf),
                basic_streambuf::egptr(this as *const basic_streambuf),
            );
        }
        basic_string_view::new()
    }
}

impl rt::Destroy for basic_stringbuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_stringbuf) { basic_stringbuf::destroy(this) }
}

// Class template basic_ostringstream [ostringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_ostringstream {
    pub vptr: *const rt::Table,
    pub __sb: basic_stringbuf,
    pub base: basic_ios,
}

impl basic_ostringstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_ostringstream_vtt.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_stringbuf::destroy(&raw mut (*this).__sb);
        basic_ostream::destroy_base(this as *mut basic_ostream, vtt.add(1));
    }

    /// [ostringstream.cons] Constructors:
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);

        Self::construct_base(this, basic_ostringstream_vtt.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_ostream::construct_base_with_sb(
            this as *mut basic_ostream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_stringbuf::construct(&raw mut (*this).__sb, ios_base::OUT);
    }

    #[inline]
    pub unsafe fn str(ret: *mut basic_string<i8>, this: *const Self) {
        basic_stringbuf::str(ret, &raw const (*this).__sb);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicOstringstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut basic_ostringstream),
    pub delete: unsafe extern "C" fn(*mut basic_ostringstream),
}

impl rt::Destroy for basic_ostringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_ostringstream) { basic_ostringstream::destroy(this) }
}

// Class template basic_stringstream [stringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_stringstream {
    pub vptr: *const rt::Table,
    pub __gc: isize,
    pub vptr_16: *const rt::Table,
    pub __sb: basic_stringbuf,
    pub base: basic_ios,
}

impl basic_stringstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_stringstream_vtt.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        basic_stringbuf::destroy(&raw mut (*this).__sb);
        basic_iostream::destroy_base(this as *mut basic_iostream, vtt.add(1));
    }

    /// [stringstream.cons] constructors
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);

        Self::construct_base(this, basic_stringstream_vtt.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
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
        basic_stringbuf::construct(&raw mut (*this).__sb, ios_base::IN | ios_base::OUT);
    }

    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, __s: *const basic_string<i8>, __wch: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);

        Self::construct_base_with_s(this, basic_stringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_with_s(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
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
        basic_stringbuf::construct_with_s(&raw mut (*this).__sb, __s, __wch);
    }

    #[inline]
    pub unsafe fn str(ret: *mut basic_string<i8>, this: *const Self) {
        basic_stringbuf::str(ret, &raw const (*this).__sb);
    }
}

impl rt::Destroy for basic_stringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_stringstream) { basic_stringstream::destroy(this) }
}
