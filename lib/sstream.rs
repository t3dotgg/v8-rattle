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

use crate::copies::lib::istream::iostream;
use crate::imports::{basic_ostringstream_vtt, basic_stringbuf_vtable, basic_stringstream_vtt};
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::ostream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// Class template basic_stringbuf [stringbuf]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stringbuf {
    pub base: streambuf,
    pub __str: string,
    pub __hm: Ptr<i8>,
    pub __mode: u32,
}

rt::derives!(stringbuf, base: streambuf);

impl stringbuf {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = basic_stringbuf_vtable.p().cast::<usize>().add(2).cast();
        self.__str.destroy();
        streambuf::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __wch: u32) {
        streambuf::construct(self);

        self.m().vptr = basic_stringbuf_vtable.p().cast::<usize>().add(2).cast();
        self.m().__str = string::new();

        self.m().__hm = Ptr::null();
        self.m().__mode = __wch;
        // it is implementation-defined whether we initialize eback() & friends to nullptr, and libc++ doesn't
        self.__init_buf_ptrs();
    }

    #[inline]
    pub unsafe fn construct_with_value_copy(&self, __s: Ptr<string>, __wch: u32) {
        streambuf::construct(self);

        self.m().vptr = basic_stringbuf_vtable.p().cast::<usize>().add(2).cast();
        self.m().__str = string::with_i8(__s.get_allocator());

        self.m().__hm = Ptr::null();
        self.m().__mode = __wch;
        self.str_with_string_copy(__s);
    }

    #[inline]
    pub unsafe fn str(&self, ret: Ptr<string>) { self.str_with_sa(ret, Ptr::to(&mut self.__str.get_allocator())); }

    #[inline]
    pub unsafe fn str_with_sa(&self, ret: Ptr<string>, __sa: Ptr<allocator<i8>>) {
        *ret.m() = string::with_string_view(self.view(), *__sa);
    }

    #[inline]
    pub unsafe fn str_with_string_copy(&self, __s: Ptr<string>) {
        self.__str.assign_str_str_2(__s);
        self.__init_buf_ptrs();
    }

    pub unsafe fn __init_buf_ptrs(&self) {
        self.m().__hm = Ptr::null();
        let data: Ptr<i8> = self.__str.data_mut();
        let mut sz: usize = self.__str.size();
        if (self.__mode & ios_base::IN) != 0 {
            self.m().__hm = data.add(sz);
            self.setg(data, data, self.__hm);
        }
        if (self.__mode & ios_base::OUT) != 0 {
            self.m().__hm = data.add(sz);
            self.__str.resize(self.__str.capacity::<{ string::MIN_CAP }>());
            self.setp(data, data.add(self.__str.size()));
            if (self.__mode & (ios_base::APP | ios_base::ATE)) != 0 {
                while sz > 2147483647 {
                    self.pbump(i32::MAX);
                    sz -= 2147483647;
                }
                if sz > 0 {
                    self.pbump(sz as i32);
                }
            }
        }
    }

    pub unsafe fn view(&self) -> string_view {
        if (self.__mode & ios_base::OUT) != 0 {
            if self.__hm < self.pptr() {
                self.m().__hm = self.pptr();
            }
            return string_view::with_begin(self.pbase(), self.__hm);
        } else if (self.__mode & ios_base::IN) != 0 {
            return string_view::with_begin(self.eback(), self.egptr());
        }
        string_view::new()
    }
}

impl rt::Destroy for stringbuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut stringbuf) { stringbuf::destroy(&*this) }
}

// Class template basic_ostringstream [ostringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostringstream {
    pub vptr: Ptr<rt::Table>,
    pub __sb: stringbuf,
    pub base: ios,
}

rt::derives!(ostringstream, base: ios);

impl ostringstream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(basic_ostringstream_vtt.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.destroy();
        self.p().cast::<ostream>().destroy_base(vtt.add(1));
    }

    /// [ostringstream.cons] Constructors:
    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();

        self.construct_base(basic_ostringstream_vtt.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.__sb.p().cast());

        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct(ios_base::OUT);
    }

    #[inline]
    pub unsafe fn str(&self, ret: Ptr<string>) { self.__sb.str(ret); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstringstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut ostringstream),
    pub delete: unsafe extern "C" fn(*mut ostringstream),
}

impl rt::Destroy for ostringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut ostringstream) { ostringstream::destroy(&*this) }
}

// Class template basic_stringstream [stringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stringstream {
    pub vptr: Ptr<rt::Table>,
    pub __gc: isize,
    pub vptr_16: Ptr<rt::Table>,
    pub __sb: stringbuf,
    pub base: ios,
}

rt::derives!(stringstream, base: ios);

impl stringstream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(basic_stringstream_vtt.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(8);
        self.m().vptr_16 = *vtt.add(9);
        self.__sb.destroy();
        self.p().cast::<iostream>().destroy_base(vtt.add(1));
    }

    /// [stringstream.cons] constructors
    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();

        self.construct_base(basic_stringstream_vtt.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(8);
        self.m().vptr_16 = *vtt.add(9);
        self.p().cast::<iostream>().construct_base(vtt.add(1), self.__sb.p().cast());

        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(8);
        self.m().vptr_16 = *vtt.add(9);
        self.__sb.construct(ios_base::IN | ios_base::OUT);
    }

    #[inline]
    pub unsafe fn construct_with_string_copy(&self, __s: Ptr<string>, __wch: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();

        self.construct_base_with_string_copy(basic_stringstream_vtt.p().cast(), __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_with_string_copy(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<string>, __wch: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(8);
        self.m().vptr_16 = *vtt.add(9);
        self.p().cast::<iostream>().construct_base(vtt.add(1), self.__sb.p().cast());

        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(8);
        self.m().vptr_16 = *vtt.add(9);
        self.__sb.construct_with_value_copy(__s, __wch);
    }

    #[inline]
    pub unsafe fn str(&self, ret: Ptr<string>) { self.__sb.str(ret); }
}

impl rt::Destroy for stringstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut stringstream) { stringstream::destroy(&*this) }
}
