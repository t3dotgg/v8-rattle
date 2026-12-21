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

use crate::copies::lib::istream::{iostream, istream};
use crate::imports::{basic_istringstream_vtt, basic_stringbuf_vtable, basic_stringstream_vtt};
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::{ostringstream, stringbuf, stringstream};
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl stringbuf {
    #[inline]
    pub unsafe fn construct_with_value(&self, __s: Ptr<string>, __wch: u32) {
        streambuf::construct(self);
        self.m().vptr = basic_stringbuf_vtable.p().cast::<usize>().add(2).cast();
        self.m().__str = string::new_move(__s);
        self.m().__hm = Ptr::null();
        self.m().__mode = __wch;
        self.__init_buf_ptrs();
    }

    #[inline]
    pub unsafe fn str_move(&self, ret: Ptr<string>) {
        let view = self.view();
        let pos = if view.empty() { 0isize } else { rt::ptr_diff(view.data(), self.__str.data_mut()) } as usize;
        // In C++23, this is just string_type(std::move(__str_), __pos, __view.size(), __str_.get_allocator());
        // But we need something that works in C++20 also.
        *ret.m() = string::with_str(self.__str.p(), self.__str.get_allocator());
        let _result = rt::guard(ret);
        ret.resize(pos.wrapping_add(view.size()));
        ret.erase_usize(0, pos);
        self.__init_buf_ptrs();
        core::mem::forget(_result);
    }
}

// Class template basic_istringstream [istringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istringstream {
    pub vptr: Ptr<rt::Table>,
    pub __gc: isize,
    pub __sb: stringbuf,
    pub base: ios,
}

rt::derives!(istringstream, base: ios);

impl istringstream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(basic_istringstream_vtt.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.destroy();
        self.p().cast::<istream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct_copy(&self, __s: Ptr<string>, __wch: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base_copy(basic_istringstream_vtt.p().cast(), __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_copy(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<string>, __wch: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<istream>().construct_base(vtt.add(1), self.__sb.p().cast());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct_with_value_copy(__s, __wch | ios_base::IN);
    }
}

impl rt::Destroy for istringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut istringstream) { istringstream::destroy(&*this) }
}

impl ostringstream {
    #[inline]
    pub unsafe fn str_move(&self, ret: Ptr<string>) { self.__sb.str_move(ret); }

    #[inline]
    pub unsafe fn view(&self) -> string_view { self.__sb.view() }
}

impl stringstream {
    #[inline]
    pub unsafe fn construct_with_string(&self, __s: Ptr<string>, __wch: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base_with_string(basic_stringstream_vtt.p().cast(), __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_with_string(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<string>, __wch: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(8);
        self.m().vptr_16 = *vtt.add(9);
        self.p().cast::<iostream>().construct_base(vtt.add(1), self.__sb.p().cast());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(8);
        self.m().vptr_16 = *vtt.add(9);
        self.__sb.construct_with_value(__s, __wch);
    }
}
