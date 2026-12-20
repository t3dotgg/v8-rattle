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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{ostringstream_VTT, stringbuf_VTABLE, stringstream_VTT};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::iostream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use rt::offset_of;

// Class template basic_stringbuf [stringbuf]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stringbuf {
    pub base: streambuf,
    pub __str_: basic_string<i8>,
    pub __hm_: *mut i8,
    pub __mode_: u32,
}

impl rt::Destroy for stringbuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut stringbuf) { stringbuf::dtor(this) }
}

impl stringbuf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = (stringbuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).__str_);
        streambuf::dtor(this as *mut streambuf);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __wch: u32) {
        streambuf::ctor(this as *mut streambuf);

        (*this).base.vptr = (stringbuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::ctor(&raw mut (*this).__str_);

        (*this).__hm_ = std::ptr::null_mut::<i8>();
        (*this).__mode_ = __wch;
        // it is implementation-defined whether we initialize eback() & friends to nullptr, and libc++ doesn't
        Self::__init_buf_ptrs(this);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_u32_c9bd1(this: *mut Self, __s: *const basic_string<i8>, __wch: u32) {
        streambuf::ctor(this as *mut streambuf);

        (*this).base.vptr = (stringbuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        <basic_string<i8>>::ctor_allocator_i8_ref(&raw mut (*this).__str_, <basic_string<i8>>::get_allocator(__s));

        (*this).__hm_ = std::ptr::null_mut::<i8>();
        (*this).__mode_ = __wch;
        Self::__Cr_str__string_ref_6dad7(this, __s);
    }

    #[inline]
    pub unsafe fn str__const(ret: *mut basic_string<i8>, this: *const Self) {
        Self::str__allocator_i8(ret, this, &<basic_string<i8>>::get_allocator(&raw const (*this).__str_));
    }

    #[inline]
    pub unsafe fn str__allocator_i8(ret: *mut basic_string<i8>, this: *const Self, __sa: *const allocator<i8>) {
        <basic_string<i8>>::ctor_string_view_0(ret, Self::view(this), *__sa);
    }

    #[inline]
    pub unsafe fn __Cr_str__string_ref_6dad7(this: *mut Self, __s: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).__str_, __s);
        Self::__init_buf_ptrs(this);
    }

    pub unsafe fn __init_buf_ptrs(this: *mut Self) {
        (*this).__hm_ = std::ptr::null_mut::<i8>();
        let data: *mut i8 = <basic_string<i8>>::__Cr_data_2ff9e(&raw mut (*this).__str_);
        let mut sz: usize = <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*this).__str_);
        if ((*this).__mode_ & ios_base::in_) != 0 {
            (*this).__hm_ = data.add(sz);
            streambuf::setg(this as *mut streambuf, data, data, (*this).__hm_);
        }
        if ((*this).__mode_ & ios_base::out) != 0 {
            (*this).__hm_ = data.add(sz);
            <basic_string<i8>>::__Cr_resize_usize_e5ae4(
                &raw mut (*this).__str_,
                <basic_string<i8>>::__Cr_capacity_const_ace72(&raw const (*this).__str_),
            );
            streambuf::setp(
                this as *mut streambuf,
                data,
                data.add(<basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*this).__str_)),
            );
            if ((*this).__mode_ & (ios_base::app | ios_base::ate)) != 0 {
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

    pub unsafe fn view(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        if ((*this).__mode_ & ios_base::out) != 0 {
            if (*(this as *mut Self)).__hm_ < streambuf::pptr(this as *const streambuf) {
                (*(this as *mut Self)).__hm_ = streambuf::pptr(this as *const streambuf);
            }
            return basic_string_view::<i8, char_traits_i8>::new_i8_ptr_i8_ptr_340(
                streambuf::pbase(this as *const streambuf),
                (*(this as *mut Self)).__hm_,
            );
        } else if ((*this).__mode_ & ios_base::in_) != 0 {
            return basic_string_view::<i8, char_traits_i8>::new_i8_ptr_i8_ptr_340(
                streambuf::eback(this as *const streambuf),
                streambuf::egptr(this as *const streambuf),
            );
        }
        basic_string_view::<i8, char_traits_i8>::new()
    }
}

// Class template basic_ostringstream [ostringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostringstream_vtable {
    pub destroy: unsafe extern "C" fn(*mut ostringstream),
    pub delete: unsafe extern "C" fn(*mut ostringstream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostringstream {
    pub vptr: *const rt::Table,
    pub __sb_: stringbuf,
    pub base: ios,
}

impl rt::Destroy for ostringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut ostringstream) { ostringstream::dtor(this) }
}

impl ostringstream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, ostringstream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::dtor(&raw mut (*this).__sb_);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }

    /// [ostringstream.cons] Constructors:
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::ctor_base(this, ostringstream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::ctor(&raw mut (*this).__sb_, ios_base::out);
    }

    #[inline]
    pub unsafe fn str__const(ret: *mut basic_string<i8>, this: *const Self) {
        stringbuf::str__const(ret, &raw const (*this).__sb_);
    }
}

// Class template basic_stringstream [stringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stringstream {
    pub vptr: *const rt::Table,
    pub __gc_: isize,
    pub vptr_16: *const rt::Table,
    pub __sb_: stringbuf,
    pub base: ios,
}

impl rt::Destroy for stringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut stringstream) { stringstream::dtor(this) }
}

impl stringstream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, stringstream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::dtor(&raw mut (*this).__sb_);
        iostream::dtor_base(this as *mut iostream, vtt.add(1));
    }

    /// [stringstream.cons] constructors
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::ctor_base(this, stringstream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        iostream::ctor_base(this as *mut iostream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::ctor(&raw mut (*this).__sb_, ios_base::in_ | ios_base::out);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_u32_e9045(this: *mut Self, __s: *const basic_string<i8>, __wch: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::__Cr_ctor_base_string_ref_u32_1150a(this, stringstream_VTT.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_base_string_ref_u32_1150a(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        iostream::ctor_base(this as *mut iostream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(8);
        (*this).vptr_16 = *vtt.add(9);
        stringbuf::__Cr_ctor_string_ref_u32_c9bd1(&raw mut (*this).__sb_, __s, __wch);
    }

    #[inline]
    pub unsafe fn str__const(ret: *mut basic_string<i8>, this: *const Self) {
        stringbuf::str__const(ret, &raw const (*this).__sb_);
    }
}
