//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/num.h

use crate::lib::__locale_dir::locale::locale_facet;
use crate::lib::string::basic_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numpunct_i8 {
    pub base: locale_facet,
    pub __decimal_point_: i8,
    pub __thousands_sep_: i8,
    pub __grouping_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numpunct_i8_vtable {
    pub destroy: unsafe extern "C" fn(*mut numpunct_i8),
    pub delete: unsafe extern "C" fn(*mut numpunct_i8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut numpunct_i8),
    pub do_decimal_point: unsafe extern "C" fn(*const numpunct_i8) -> i8,
    pub do_thousands_sep: unsafe extern "C" fn(*const numpunct_i8) -> i8,
    pub do_grouping: unsafe extern "C" fn(*mut basic_string<i8>, *const numpunct_i8),
    pub do_truename: unsafe extern "C" fn(*mut basic_string<i8>, *const numpunct_i8),
    pub do_falsename: unsafe extern "C" fn(*mut basic_string<i8>, *const numpunct_i8),
}

impl numpunct_i8 {
    #[inline]
    pub unsafe fn decimal_point(this: *const Self) -> i8 {
        ((**(this as *const *const numpunct_i8_vtable)).do_decimal_point)(this)
    }

    #[inline]
    pub unsafe fn thousands_sep(this: *const Self) -> i8 {
        ((**(this as *const *const numpunct_i8_vtable)).do_thousands_sep)(this)
    }

    #[inline]
    pub unsafe fn grouping(ret: *mut basic_string<i8>, this: *const Self) {
        ((**(this as *const *const numpunct_i8_vtable)).do_grouping)(ret, this);
    }

    #[inline]
    pub unsafe fn truename(ret: *mut basic_string<i8>, this: *const Self) {
        ((**(this as *const *const numpunct_i8_vtable)).do_truename)(ret, this);
    }

    #[inline]
    pub unsafe fn falsename(ret: *mut basic_string<i8>, this: *const Self) {
        ((**(this as *const *const numpunct_i8_vtable)).do_falsename)(ret, this);
    }
}
