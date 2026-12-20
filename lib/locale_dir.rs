//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/codecvt.h, third_party/libc++/src/include/__locale_dir/ctype.h, third_party/libc++/src/include/__locale_dir/ctype_base.h, third_party/libc++/src/include/__locale_dir/locale.h, third_party/libc++/src/include/__locale_dir/num.h, third_party/libc++/src/include/__locale_dir/pad_and_output.h

use crate::imports;
use crate::imports::{dispose_39, id, id_3, id_ostreambuf_iterator, use_facet};
use crate::lib::algorithm::{__unwrap_iter_impl, copy, copy_2};
use crate::lib::ctype::{I_SALPHA, I_SDIGIT, I_SSPACE};
use crate::lib::ios::ios_base;
use crate::lib::iterator::{SpecializedAlgorithmStr, ostreambuf_iterator};
use crate::lib::memory::{__shared_count, allocator};
use crate::lib::mutex::once_flag;
use crate::lib::ostream::{Put, PutI64};
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::utility::__private_constructor_tag;
use crate::lib::x86_64_linux_gnu::bits::types::mbstate_t::__mbstate_t;
use crate::opaque::locale_imp;
#[cfg(feature = "testing")]
use crate::lib::istream::Get;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::locale_dir::num_get;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::istreambuf_iterator;

// codecvt_base

#[repr(C)]
#[derive(Clone, Copy)]
pub struct codecvt_base {
    pub _empty: u8,
}

pub type codecvt_base_result = u32;
impl codecvt_base {
    pub const OK: codecvt_base_result = 0;
    pub const PARTIAL: codecvt_base_result = 1;
    pub const ERROR: codecvt_base_result = 2;
    pub const NOCONV: codecvt_base_result = 3;
}

// template <> class codecvt<char, char, mbstate_t>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct codecvt {
    pub base: locale_facet,
}

impl codecvt {
    #[inline]
    pub unsafe fn always_noconv(this: *const Self) -> bool {
        ((**(this as *const *const CodecvtVtable)).do_always_noconv)(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodecvtVtable {
    pub destroy: unsafe extern "C" fn(*mut codecvt),
    pub delete: unsafe extern "C" fn(*mut codecvt),
    pub __on_zero_shared: unsafe extern "C" fn(*mut codecvt),
    pub do_out: unsafe extern "C" fn(
        *const codecvt,
        *mut __mbstate_t,
        *const i8,
        *const i8,
        *mut *const i8,
        *mut i8,
        *mut i8,
        *mut *mut i8,
    ) -> codecvt_base_result,
    pub do_in: unsafe extern "C" fn(
        *const codecvt,
        *mut __mbstate_t,
        *const i8,
        *const i8,
        *mut *const i8,
        *mut i8,
        *mut i8,
        *mut *mut i8,
    ) -> codecvt_base_result,
    pub do_unshift:
        unsafe extern "C" fn(*const codecvt, *mut __mbstate_t, *mut i8, *mut i8, *mut *mut i8) -> codecvt_base_result,
    pub do_encoding: unsafe extern "C" fn(*const codecvt) -> i32,
    pub do_always_noconv: unsafe extern "C" fn(*const codecvt) -> bool,
    pub do_length: unsafe extern "C" fn(*const codecvt, *mut __mbstate_t, *const i8, *const i8, usize) -> i32,
    pub do_max_length: unsafe extern "C" fn(*const codecvt) -> i32,
}

#[inline]
pub unsafe fn __libcpp_isascii(__c: i32) -> bool { (__c & !0x7F) == 0 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ctype {
    pub base: locale_facet,
    pub __tab: *const u16,
    pub __del: bool,
}

impl ctype {
    #[inline]
    pub unsafe fn is(this: *const Self, __m: u16, __c: i8) -> bool {
        if __libcpp_isascii(__c as i32) { (*(*this).__tab.offset(__c as isize) & __m) != 0 } else { false }
    }

    #[inline]
    pub unsafe fn tolower(this: *const Self, __c: i8) -> i8 {
        ((**(this as *const *const CtypeVtable)).do_tolower)(this, __c)
    }

    #[inline]
    pub unsafe fn tolower_ptr(this: *const Self, __low: *mut i8, __high: *const i8) -> *const i8 {
        ((**(this as *const *const CtypeVtable)).do_tolower_2)(this, __low, __high)
    }

    #[inline]
    pub unsafe fn widen(this: *const Self, __c: i8) -> i8 {
        ((**(this as *const *const CtypeVtable)).do_widen)(this, __c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CtypeVtable {
    pub destroy: unsafe extern "C" fn(*mut ctype),
    pub delete: unsafe extern "C" fn(*mut ctype),
    pub __on_zero_shared: unsafe extern "C" fn(*mut ctype),
    pub do_toupper: unsafe extern "C" fn(*const ctype, i8) -> i8,
    pub do_toupper_2: unsafe extern "C" fn(*const ctype, *mut i8, *const i8) -> *const i8,
    pub do_tolower: unsafe extern "C" fn(*const ctype, i8) -> i8,
    pub do_tolower_2: unsafe extern "C" fn(*const ctype, *mut i8, *const i8) -> *const i8,
    pub do_widen: unsafe extern "C" fn(*const ctype, i8) -> i8,
    pub do_widen_2: unsafe extern "C" fn(*const ctype, *const i8, *const i8, *mut i8) -> *const i8,
    pub do_narrow: unsafe extern "C" fn(*const ctype, i8, i8) -> i8,
    pub do_narrow_2: unsafe extern "C" fn(*const ctype, *const i8, *const i8, i8, *mut i8) -> *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ctype_base {
    pub _empty: u8,
}

impl ctype_base {
    pub const SPACE: u16 = I_SSPACE as u16;

    pub const ALPHA: u16 = I_SALPHA as u16;

    pub const DIGIT: u16 = I_SDIGIT as u16;

    pub const ALNUM: u16 = Self::ALPHA | Self::DIGIT;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale {
    pub __locale: *mut locale_imp,
}

impl locale {
    #[inline]
    pub unsafe fn new(p1: __private_constructor_tag, __loc: *mut locale_imp) -> Self { Self { __locale: __loc } }
}

impl rt::Destroy for locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut locale) { dispose_39(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale_facet {
    pub base: __shared_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale_id {
    pub __flag: once_flag,
    pub __id: i32,
}

#[inline]
pub unsafe fn has_facet(__l: *const locale) -> bool { imports::has_facet(__l, id.p()) }

#[inline]
pub unsafe fn use_facet_codecvt(__l: *const locale) -> *const codecvt { use_facet(__l, id.p()) as *const codecvt }

#[inline]
pub unsafe fn use_facet_ctype(__l: *const locale) -> *const ctype { use_facet(__l, id_3.p()) as *const ctype }

#[inline]
pub unsafe fn use_facet_num_put(__l: *const locale) -> *const num_put {
    use_facet(__l, id_ostreambuf_iterator.p()) as *const num_put
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numpunct {
    pub base: locale_facet,
    pub __decimal_point: i8,
    pub __thousands_sep: i8,
    pub __grouping: string,
}

impl numpunct {
    #[inline]
    pub unsafe fn decimal_point(this: *const Self) -> i8 {
        ((**(this as *const *const NumpunctVtable)).do_decimal_point)(this)
    }

    #[inline]
    pub unsafe fn thousands_sep(this: *const Self) -> i8 {
        ((**(this as *const *const NumpunctVtable)).do_thousands_sep)(this)
    }

    #[inline]
    pub unsafe fn grouping(ret: *mut string, this: *const Self) {
        ((**(this as *const *const NumpunctVtable)).do_grouping)(ret, this);
    }

    #[inline]
    pub unsafe fn truename(ret: *mut string, this: *const Self) {
        ((**(this as *const *const NumpunctVtable)).do_truename)(ret, this);
    }

    #[inline]
    pub unsafe fn falsename(ret: *mut string, this: *const Self) {
        ((**(this as *const *const NumpunctVtable)).do_falsename)(ret, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumpunctVtable {
    pub destroy: unsafe extern "C" fn(*mut numpunct),
    pub delete: unsafe extern "C" fn(*mut numpunct),
    pub __on_zero_shared: unsafe extern "C" fn(*mut numpunct),
    pub do_decimal_point: unsafe extern "C" fn(*const numpunct) -> i8,
    pub do_thousands_sep: unsafe extern "C" fn(*const numpunct) -> i8,
    pub do_grouping: unsafe extern "C" fn(*mut string, *const numpunct),
    pub do_truename: unsafe extern "C" fn(*mut string, *const numpunct),
    pub do_falsename: unsafe extern "C" fn(*mut string, *const numpunct),
}

#[cfg(feature = "benchmarks")]
rt::forward!(num_get as Get<isize>: get(this: *const Self, __b: istreambuf_iterator, __e: istreambuf_iterator, __iob: *mut ios_base, __err: *mut u32, __v: *mut isize) -> istreambuf_iterator = Self::get);
#[cfg(feature = "testing")]
rt::forward!(num_get as Get<usize>: get(this: *const Self, __b: istreambuf_iterator, __e: istreambuf_iterator, __iob: *mut ios_base, __err: *mut u32, __v: *mut usize) -> istreambuf_iterator = Self::get_usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct num_put {
    pub base: locale_facet,
}

impl num_put {
    #[inline]
    pub unsafe fn put(
        this: *const Self,
        __s: ostreambuf_iterator,
        __iob: *mut ios_base,
        __fl: i8,
        __v: bool,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumPutVtable)).do_put)(this, rt::same_bytes(__s), __iob, __fl, __v))
    }

    #[inline]
    pub unsafe fn put_isize(
        this: *const Self,
        __s: ostreambuf_iterator,
        __iob: *mut ios_base,
        __fl: i8,
        __v: isize,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumPutVtable)).do_put_2)(this, rt::same_bytes(__s), __iob, __fl, __v))
    }

    #[inline]
    pub unsafe fn put_i64(
        this: *const Self,
        __s: ostreambuf_iterator,
        __iob: *mut ios_base,
        __fl: i8,
        __v: i64,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumPutVtable)).do_put_3)(this, rt::same_bytes(__s), __iob, __fl, __v))
    }

    #[inline]
    pub unsafe fn put_usize(
        this: *const Self,
        __s: ostreambuf_iterator,
        __iob: *mut ios_base,
        __fl: i8,
        __v: usize,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumPutVtable)).do_put_4)(this, rt::same_bytes(__s), __iob, __fl, __v))
    }

    #[inline]
    pub unsafe fn put_u64(
        this: *const Self,
        __s: ostreambuf_iterator,
        __iob: *mut ios_base,
        __fl: i8,
        __v: u64,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumPutVtable)).do_put_5)(this, rt::same_bytes(__s), __iob, __fl, __v))
    }

    #[inline]
    pub unsafe fn put_f64(
        this: *const Self,
        __s: ostreambuf_iterator,
        __iob: *mut ios_base,
        __fl: i8,
        __v: f64,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumPutVtable)).do_put_6)(this, rt::same_bytes(__s), __iob, __fl, __v))
    }

    #[inline]
    pub unsafe fn put_void(
        this: *const Self,
        __s: ostreambuf_iterator,
        __iob: *mut ios_base,
        __fl: i8,
        __v: *const rt::c_void,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((**(this as *const *const NumPutVtable)).do_put_8)(this, rt::same_bytes(__s), __iob, __fl, __v))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumPutVtable {
    pub destroy: unsafe extern "C" fn(*mut num_put),
    pub delete: unsafe extern "C" fn(*mut num_put),
    pub __on_zero_shared: unsafe extern "C" fn(*mut num_put),
    pub do_put: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, bool) -> usize,
    pub do_put_2: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, isize) -> usize,
    pub do_put_3: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, i64) -> usize,
    pub do_put_4: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, usize) -> usize,
    pub do_put_5: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, u64) -> usize,
    pub do_put_6: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, f64) -> usize,
    pub do_put_7: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, rt::InMemory<[u64; 3]>) -> usize,
    pub do_put_8: unsafe extern "C" fn(*const num_put, usize, *mut ios_base, i8, *const rt::c_void) -> usize,
}

rt::forward!(num_put as Put<bool>: put(this: *const Self, __s: ostreambuf_iterator, __iob: *mut ios_base, __fl: i8, __v: bool) -> ostreambuf_iterator = Self::put);
rt::forward!(num_put as Put<isize>: put(this: *const Self, __s: ostreambuf_iterator, __iob: *mut ios_base, __fl: i8, __v: isize) -> ostreambuf_iterator = Self::put_isize);
rt::forward!(num_put as PutI64<i64>: put(this: *const Self, __s: ostreambuf_iterator, __iob: *mut ios_base, __fl: i8, __v: i64) -> ostreambuf_iterator = Self::put_i64);
rt::forward!(num_put as Put<usize>: put(this: *const Self, __s: ostreambuf_iterator, __iob: *mut ios_base, __fl: i8, __v: usize) -> ostreambuf_iterator = Self::put_usize);
rt::forward!(num_put as PutI64<u64>: put(this: *const Self, __s: ostreambuf_iterator, __iob: *mut ios_base, __fl: i8, __v: u64) -> ostreambuf_iterator = Self::put_u64);
rt::forward!(num_put as Put<f64>: put(this: *const Self, __s: ostreambuf_iterator, __iob: *mut ios_base, __fl: i8, __v: f64) -> ostreambuf_iterator = Self::put_f64);
rt::forward!(num_put as Put<*const rt::c_void>: put(this: *const Self, __s: ostreambuf_iterator, __iob: *mut ios_base, __fl: i8, __v: *const rt::c_void) -> ostreambuf_iterator = Self::put_void);

pub unsafe fn __pad_and_output(
    mut __s: ostreambuf_iterator,
    __ob: *const i8,
    __op: *const i8,
    __oe: *const i8,
    __iob: *mut ios_base,
    __fl: i8,
) -> ostreambuf_iterator {
    if __s.__sbuf.is_null() {
        return __s;
    }
    let sz: isize = rt::ptr_diff(__oe, __ob);
    let mut ns: isize = ios_base::width(__iob);
    if ns > sz {
        ns = ns.wrapping_sub(sz);
    } else {
        ns = 0;
    }
    __s = copy::<*const i8, ostreambuf_iterator, ()>(__ob, __op, __s);
    if ns > 0 {
        rt::scoped!(string, sp = rt::ok!(string::with_n(ns as usize, __fl, rt::zeroed!(allocator<i8>))));
        if streambuf::sputn(__s.__sbuf, string::data_mut(&raw mut sp), ns) != ns {
            __s.__sbuf = std::ptr::null_mut::<streambuf>();
            return __s;
        }
    }
    __s = copy::<*const i8, ostreambuf_iterator, ()>(__op, __oe, __s);
    ios_base::width_with_wide(__iob, 0);
    __s
}

pub unsafe fn __pad_and_output_2(
    mut __s: ostreambuf_iterator,
    __ob: *const i8,
    __op: *const i8,
    __oe: *const i8,
    __iob: *mut ios_base,
    __fl: i8,
) -> ostreambuf_iterator {
    if __s.__sbuf.is_null() {
        return __s;
    }
    let sz: isize = rt::ptr_diff(__oe, __ob);
    let mut ns = ios_base::width(__iob);
    if ns > sz {
        ns = ns.wrapping_sub(sz);
    } else {
        ns = 0;
    }
    __s = copy_2::<*const i8, ostreambuf_iterator, SpecializedAlgorithmStr, __unwrap_iter_impl<*const i8>>(
        __ob, __op, __s,
    );
    if ns > 0 {
        rt::scoped!(string, sp = string::with_n(ns as usize, __fl, rt::zeroed!(allocator<i8>)));
        if streambuf::sputn(__s.__sbuf, string::data_mut(&raw mut sp), ns) != ns {
            __s.__sbuf = std::ptr::null_mut::<streambuf>();
            return __s;
        }
    }
    __s = copy_2::<*const i8, ostreambuf_iterator, SpecializedAlgorithmStr, __unwrap_iter_impl<*const i8>>(
        __op, __oe, __s,
    );
    ios_base::width_with_wide(__iob, 0);
    __s
}
