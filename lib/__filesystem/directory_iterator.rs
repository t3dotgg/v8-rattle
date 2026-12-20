// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/directory_iterator.h

use crate::imports::{
    __libcpp_verbose_abort_87ddb, ctor_path_ref_error_code_ptr_directory_options, filesystem___dereference_const_56046,
    filesystem___increment_error_code_ptr_e68f8,
};
use crate::lib::__filesystem::directory_entry::directory_entry;
use crate::lib::__filesystem::directory_options::directory_options_;
use crate::lib::__filesystem::path::path;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__system_error::error_code::error_code;
use crate::opaque::__dir_stream;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct directory_iterator {
    pub __imp_: shared_ptr<__dir_stream, *mut __dir_stream>,
}

impl rt::Destroy for directory_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut directory_iterator) { directory_iterator::dtor(this) }
}

impl directory_iterator {
    /// ctor & dtor
    #[inline]
    pub unsafe fn new() -> Self { Self { __imp_: shared_ptr::<__dir_stream, *mut __dir_stream>::__Cr_new_2f63b() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __p: *const path) {
        ctor_path_ref_error_code_ptr_directory_options(
            this,
            __p,
            std::ptr::null_mut::<error_code>(),
            directory_options_::none,
        );
    }

    #[inline]
    pub unsafe fn filesystem_new_directory_iterator_ref_42798(p1: Self) -> Self {
        Self { __imp_: shared_ptr::<__dir_stream, *mut __dir_stream>::__Cr_new_T_d58d3(p1.__imp_) }
    }

    #[inline]
    pub unsafe fn filesystem_new_directory_iterator_ref_dfb85(p1: *mut Self) -> Self {
        Self { __imp_: shared_ptr::<__dir_stream, *mut __dir_stream>::__Cr_new_T_8c1f9(&raw mut (*p1).__imp_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<__dir_stream, *mut __dir_stream>::dtor(&raw mut (*this).__imp_);
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const directory_entry {
        // Note: this check duplicates a check in `__dereference()`.
        rt::check!((*this).__imp_.__Cr_to_bool_const_8afed(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"directory_iterator.h:77: libc++ Hardening assertion __imp_ failed: The end iterator cannot be dereferenced\n".as_ptr()));
        filesystem___dereference_const_56046(this)
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        filesystem___increment_error_code_ptr_e68f8(this, std::ptr::null_mut::<error_code>())
    }
}

#[inline]
pub unsafe fn op_eq(__lhs: directory_iterator, __rhs: directory_iterator) -> bool {
    crate::lib::__memory::shared_ptr::op_eq::<__dir_stream>(__lhs.__imp_, __rhs.__imp_)
}

#[inline]
pub unsafe fn op_ne(__lhs: directory_iterator, __rhs: directory_iterator) -> bool { !op_eq(__lhs, __rhs) }

#[inline]
pub unsafe fn begin(mut __iter: directory_iterator) -> directory_iterator {
    let _iter = rt::guard(&raw mut __iter);
    directory_iterator::filesystem_new_directory_iterator_ref_dfb85(&raw mut __iter)
}

#[inline]
pub unsafe fn end(mut p1: directory_iterator) -> directory_iterator {
    let _unnamed = rt::guard(&raw mut p1);
    directory_iterator::new()
}
