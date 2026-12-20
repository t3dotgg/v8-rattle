//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/num.h

use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__locale_dir::locale::locale_facet;
use crate::lib::ios::ios_base;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct num_put_i8 {
    pub base: locale_facet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct num_put_i8_vtable {
    pub destroy: unsafe extern "C" fn(*mut num_put_i8),
    pub delete: unsafe extern "C" fn(*mut num_put_i8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut num_put_i8),
    pub do_put: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, bool) -> usize,
    pub do_put_2: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, isize) -> usize,
    pub do_put_3: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, i64) -> usize,
    pub do_put_4: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, usize) -> usize,
    pub do_put_5: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, u64) -> usize,
    pub do_put_6: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, f64) -> usize,
    pub do_put_7: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, rt::InMemory<[u64; 3]>) -> usize,
    pub do_put_8: unsafe extern "C" fn(*const num_put_i8, usize, *mut ios_base, i8, *const rt::c_void) -> usize,
}

impl num_put_i8 {
    #[inline]
    pub unsafe fn put_bool(
        this: *const Self,
        __s: ostreambuf_iterator_i8,
        __iob: *mut ios_base,
        __fl: i8,
        __v: bool,
    ) -> ostreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_put_i8_vtable)).do_put)(
            this,
            rt::same_bytes(__s),
            __iob,
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_isize(
        this: *const Self,
        __s: ostreambuf_iterator_i8,
        __iob: *mut ios_base,
        __fl: i8,
        __v: isize,
    ) -> ostreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_put_i8_vtable)).do_put_2)(
            this,
            rt::same_bytes(__s),
            __iob,
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_i64(
        this: *const Self,
        __s: ostreambuf_iterator_i8,
        __iob: *mut ios_base,
        __fl: i8,
        __v: i64,
    ) -> ostreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_put_i8_vtable)).do_put_3)(
            this,
            rt::same_bytes(__s),
            __iob,
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_usize(
        this: *const Self,
        __s: ostreambuf_iterator_i8,
        __iob: *mut ios_base,
        __fl: i8,
        __v: usize,
    ) -> ostreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_put_i8_vtable)).do_put_4)(
            this,
            rt::same_bytes(__s),
            __iob,
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_u64(
        this: *const Self,
        __s: ostreambuf_iterator_i8,
        __iob: *mut ios_base,
        __fl: i8,
        __v: u64,
    ) -> ostreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_put_i8_vtable)).do_put_5)(
            this,
            rt::same_bytes(__s),
            __iob,
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put(
        this: *const Self,
        __s: ostreambuf_iterator_i8,
        __iob: *mut ios_base,
        __fl: i8,
        __v: f64,
    ) -> ostreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_put_i8_vtable)).do_put_6)(
            this,
            rt::same_bytes(__s),
            __iob,
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_void_ptr(
        this: *const Self,
        __s: ostreambuf_iterator_i8,
        __iob: *mut ios_base,
        __fl: i8,
        __v: *const rt::c_void,
    ) -> ostreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_put_i8_vtable)).do_put_8)(
            this,
            rt::same_bytes(__s),
            __iob,
            __fl,
            __v,
        ))
    }
}
