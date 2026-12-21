//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/locale.h, third_party/libc++/src/include/__locale_dir/num.h

use crate::imports;
use crate::imports::id_istreambuf_iterator;
use crate::lib::ios::ios_base;
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::locale_dir::{locale, locale_facet};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn use_facet(__l: Ptr<locale>) -> Ptr<num_get> {
    Ptr::new(imports::use_facet(__l.raw(), id_istreambuf_iterator.p().raw()) as *mut num_get)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct num_get {
    pub base: locale_facet,
}

rt::derives!(num_get, base: locale_facet);

impl num_get {
    #[inline]
    pub unsafe fn get_usize(
        &self,
        __b: istreambuf_iterator,
        __e: istreambuf_iterator,
        __iob: Ptr<ios_base>,
        __err: Ptr<u32>,
        __v: Ptr<usize>,
    ) -> istreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumGetVtable>>()).do_get_6)(
            self.p().raw(),
            rt::same_bytes(__b),
            rt::same_bytes(__e),
            __iob.raw(),
            __err.raw(),
            __v.raw(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumGetVtable {
    pub destroy: unsafe extern "C" fn(*mut num_get),
    pub delete: unsafe extern "C" fn(*mut num_get),
    pub __on_zero_shared: unsafe extern "C" fn(*mut num_get),
    pub do_get: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut bool) -> u64,
    pub do_get_2: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut isize) -> u64,
    pub do_get_3: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut i64) -> u64,
    pub do_get_4: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut u16) -> u64,
    pub do_get_5: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut u32) -> u64,
    pub do_get_6: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut usize) -> u64,
    pub do_get_7: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut u64) -> u64,
    pub do_get_8: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut f32) -> u64,
    pub do_get_9: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut f64) -> u64,
    pub do_get_10: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut rt::f80) -> u64,
    pub do_get_11: unsafe extern "C" fn(*const num_get, u64, u64, *mut ios_base, *mut u32, *mut Ptr<rt::c_void>) -> u64,
}
