// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/recursive_directory_iterator.h

use crate::imports::{
    ctor_path_ref_directory_options_error_code_ptr, filesystem___dereference_const_ac28f,
    filesystem___increment_error_code_ptr_47d4f,
};
use crate::lib::__filesystem::directory_entry::directory_entry;
use crate::lib::__filesystem::directory_options::directory_options;
use crate::lib::__filesystem::path::path;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__system_error::error_code::error_code;
use crate::opaque::recursive_directory_iterator___shared_imp;

/// class recursive_directory_iterator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct recursive_directory_iterator {
    pub __imp_: shared_ptr<recursive_directory_iterator___shared_imp, *mut recursive_directory_iterator___shared_imp>,
    pub __rec_: bool,
}

impl rt::Destroy for recursive_directory_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut recursive_directory_iterator) { recursive_directory_iterator::dtor(this) }
}

impl recursive_directory_iterator {
    /// constructors and destructor
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __imp_: shared_ptr::<
                recursive_directory_iterator___shared_imp,
                *mut recursive_directory_iterator___shared_imp,
            >::__Cr_new_2f63b(),
            __rec_: false,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __p: *const path, __xoptions: directory_options) {
        ctor_path_ref_directory_options_error_code_ptr(this, __p, __xoptions, std::ptr::null_mut::<error_code>());
    }

    #[inline]
    pub unsafe fn filesystem_new_recursive_directory_iterator_ref_81a1b(p1: *const Self) -> Self {
        Self {
            __imp_: shared_ptr::<
                recursive_directory_iterator___shared_imp,
                *mut recursive_directory_iterator___shared_imp,
            >::__Cr_new_T_d58d3((*p1).__imp_),
            __rec_: (*p1).__rec_,
        }
    }

    #[inline]
    pub unsafe fn filesystem_new_recursive_directory_iterator_ref_70e2d(p1: *mut Self) -> Self {
        Self {
            __imp_: shared_ptr::<
                recursive_directory_iterator___shared_imp,
                *mut recursive_directory_iterator___shared_imp,
            >::__Cr_new_T_8c1f9(&raw mut (*p1).__imp_),
            __rec_: (*p1).__rec_,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<recursive_directory_iterator___shared_imp, *mut recursive_directory_iterator___shared_imp>::dtor(
            &raw mut (*this).__imp_,
        );
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const directory_entry { filesystem___dereference_const_ac28f(this) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        filesystem___increment_error_code_ptr_47d4f(this, std::ptr::null_mut::<error_code>())
    }
}

#[inline]
pub unsafe fn op_eq(__lhs: *const recursive_directory_iterator, __rhs: *const recursive_directory_iterator) -> bool {
    crate::lib::__memory::shared_ptr::op_eq::<recursive_directory_iterator___shared_imp>(
        (*__lhs).__imp_,
        (*__rhs).__imp_,
    )
}

#[inline]
pub unsafe fn op_ne(__lhs: *const recursive_directory_iterator, __rhs: *const recursive_directory_iterator) -> bool {
    !op_eq(__lhs, __rhs)
}

#[inline]
pub unsafe fn begin(mut __iter: recursive_directory_iterator) -> recursive_directory_iterator {
    let _iter = rt::guard(&raw mut __iter);
    recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_70e2d(&raw mut __iter)
}

#[inline]
pub unsafe fn end(mut p1: recursive_directory_iterator) -> recursive_directory_iterator {
    let _unnamed = rt::guard(&raw mut p1);
    recursive_directory_iterator::new()
}
