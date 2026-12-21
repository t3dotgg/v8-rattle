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
use crate::lib::algorithm::{__unwrap_iter_impl, copy, copy_3};
use crate::lib::ctype::{I_SALPHA, I_SDIGIT, I_SSPACE};
use crate::lib::ios::ios_base;
use crate::lib::iterator::{SpecializedAlgorithmStr, ostreambuf_iterator};
use crate::lib::memory::{__shared_count, allocator};
use crate::lib::mutex::once_flag;
use crate::lib::ostream::{Put, PutI64};
use crate::lib::string::string;
use crate::lib::utility::__private_constructor_tag;
use crate::lib::x86_64_linux_gnu::bits::types::mbstate_t::__mbstate_t;
use crate::opaque::locale_imp;
use rt::{Place as _, Ptr, Text as _};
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

rt::derives!(codecvt, base: locale_facet);

impl codecvt {
    #[inline]
    pub unsafe fn always_noconv(&self) -> bool {
        ((*self.p().cast::<Ptr<CodecvtVtable>>()).do_always_noconv)(self.p().raw())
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
        *mut Ptr<i8>,
        *mut i8,
        *mut i8,
        *mut Ptr<i8>,
    ) -> codecvt_base_result,
    pub do_in: unsafe extern "C" fn(
        *const codecvt,
        *mut __mbstate_t,
        *const i8,
        *const i8,
        *mut Ptr<i8>,
        *mut i8,
        *mut i8,
        *mut Ptr<i8>,
    ) -> codecvt_base_result,
    pub do_unshift:
        unsafe extern "C" fn(*const codecvt, *mut __mbstate_t, *mut i8, *mut i8, *mut Ptr<i8>) -> codecvt_base_result,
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
    pub __tab: Ptr<u16>,
    pub __del: bool,
}

rt::derives!(ctype, base: locale_facet);

impl ctype {
    #[inline]
    pub unsafe fn is(&self, __m: u16, __c: i8) -> bool {
        if __libcpp_isascii(__c as i32) { (*self.__tab.offset(__c as isize) & __m) != 0 } else { false }
    }

    #[inline]
    pub unsafe fn tolower(&self, __c: i8) -> i8 {
        ((*self.p().cast::<Ptr<CtypeVtable>>()).do_tolower)(self.p().raw(), __c)
    }

    #[inline]
    pub unsafe fn tolower_ptr(&self, __low: Ptr<i8>, __high: Ptr<i8>) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<CtypeVtable>>()).do_tolower_2)(self.p().raw(), __low.raw(), __high.raw()))
    }

    #[inline]
    pub unsafe fn widen(&self, __c: i8) -> i8 { ((*self.p().cast::<Ptr<CtypeVtable>>()).do_widen)(self.p().raw(), __c) }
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
    pub __locale: Ptr<locale_imp>,
}

impl locale {
    #[inline]
    pub unsafe fn new(p1: __private_constructor_tag, __loc: Ptr<locale_imp>) -> Self { Self { __locale: __loc } }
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

rt::derives!(locale_facet, base: __shared_count);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale_id {
    pub __flag: once_flag,
    pub __id: i32,
}

#[inline]
pub unsafe fn has_facet(__l: Ptr<locale>) -> bool { imports::has_facet(__l.raw(), id.p().raw()) }

#[inline]
pub unsafe fn use_facet_codecvt(__l: Ptr<locale>) -> Ptr<codecvt> {
    Ptr::new(use_facet(__l.raw(), id.p().raw()) as *mut codecvt)
}

#[inline]
pub unsafe fn use_facet_ctype(__l: Ptr<locale>) -> Ptr<ctype> {
    Ptr::new(use_facet(__l.raw(), id_3.p().raw()) as *mut ctype)
}

#[inline]
pub unsafe fn use_facet_num_put(__l: Ptr<locale>) -> Ptr<num_put> {
    Ptr::new(use_facet(__l.raw(), id_ostreambuf_iterator.p().raw()) as *mut num_put)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numpunct {
    pub base: locale_facet,
    pub __decimal_point: i8,
    pub __thousands_sep: i8,
    pub __grouping: string,
}

rt::derives!(numpunct, base: locale_facet);

impl numpunct {
    #[inline]
    pub unsafe fn decimal_point(&self) -> i8 {
        ((*self.p().cast::<Ptr<NumpunctVtable>>()).do_decimal_point)(self.p().raw())
    }

    #[inline]
    pub unsafe fn thousands_sep(&self) -> i8 {
        ((*self.p().cast::<Ptr<NumpunctVtable>>()).do_thousands_sep)(self.p().raw())
    }

    #[inline]
    pub unsafe fn grouping(&self, ret: Ptr<string>) {
        ((*self.p().cast::<Ptr<NumpunctVtable>>()).do_grouping)(ret.raw(), self.p().raw());
    }

    #[inline]
    pub unsafe fn truename(&self, ret: Ptr<string>) {
        ((*self.p().cast::<Ptr<NumpunctVtable>>()).do_truename)(ret.raw(), self.p().raw());
    }

    #[inline]
    pub unsafe fn falsename(&self, ret: Ptr<string>) {
        ((*self.p().cast::<Ptr<NumpunctVtable>>()).do_falsename)(ret.raw(), self.p().raw());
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
rt::forward!(num_get as Get<isize>: get(&self, __b: istreambuf_iterator, __e: istreambuf_iterator, __iob: Ptr<ios_base>, __err: Ptr<u32>, __v: Ptr<isize>) -> istreambuf_iterator = Self::get);
#[cfg(feature = "testing")]
rt::forward!(num_get as Get<usize>: get(&self, __b: istreambuf_iterator, __e: istreambuf_iterator, __iob: Ptr<ios_base>, __err: Ptr<u32>, __v: Ptr<usize>) -> istreambuf_iterator = Self::get_usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct num_put {
    pub base: locale_facet,
}

rt::derives!(num_put, base: locale_facet);

impl num_put {
    #[inline]
    pub unsafe fn put(
        &self,
        __s: ostreambuf_iterator,
        __iob: Ptr<ios_base>,
        __fl: i8,
        __v: bool,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumPutVtable>>()).do_put)(
            self.p().raw(),
            rt::same_bytes(__s),
            __iob.raw(),
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_isize(
        &self,
        __s: ostreambuf_iterator,
        __iob: Ptr<ios_base>,
        __fl: i8,
        __v: isize,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumPutVtable>>()).do_put_2)(
            self.p().raw(),
            rt::same_bytes(__s),
            __iob.raw(),
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_i64(
        &self,
        __s: ostreambuf_iterator,
        __iob: Ptr<ios_base>,
        __fl: i8,
        __v: i64,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumPutVtable>>()).do_put_3)(
            self.p().raw(),
            rt::same_bytes(__s),
            __iob.raw(),
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_usize(
        &self,
        __s: ostreambuf_iterator,
        __iob: Ptr<ios_base>,
        __fl: i8,
        __v: usize,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumPutVtable>>()).do_put_4)(
            self.p().raw(),
            rt::same_bytes(__s),
            __iob.raw(),
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_u64(
        &self,
        __s: ostreambuf_iterator,
        __iob: Ptr<ios_base>,
        __fl: i8,
        __v: u64,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumPutVtable>>()).do_put_5)(
            self.p().raw(),
            rt::same_bytes(__s),
            __iob.raw(),
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_f64(
        &self,
        __s: ostreambuf_iterator,
        __iob: Ptr<ios_base>,
        __fl: i8,
        __v: f64,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumPutVtable>>()).do_put_6)(
            self.p().raw(),
            rt::same_bytes(__s),
            __iob.raw(),
            __fl,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn put_void(
        &self,
        __s: ostreambuf_iterator,
        __iob: Ptr<ios_base>,
        __fl: i8,
        __v: Ptr<rt::c_void>,
    ) -> ostreambuf_iterator {
        rt::same_bytes(((*self.p().cast::<Ptr<NumPutVtable>>()).do_put_8)(
            self.p().raw(),
            rt::same_bytes(__s),
            __iob.raw(),
            __fl,
            __v.raw(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumPutVtable {
    pub destroy: unsafe extern "C" fn(*mut num_put),
    pub delete: unsafe extern "C" fn(*mut num_put),
    pub __on_zero_shared: unsafe extern "C" fn(*mut num_put),
    pub do_put: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, bool) -> u64,
    pub do_put_2: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, isize) -> u64,
    pub do_put_3: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, i64) -> u64,
    pub do_put_4: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, usize) -> u64,
    pub do_put_5: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, u64) -> u64,
    pub do_put_6: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, f64) -> u64,
    pub do_put_7: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, rt::InMemory<[u64; 3]>) -> u64,
    pub do_put_8: unsafe extern "C" fn(*const num_put, u64, *mut ios_base, i8, *const rt::c_void) -> u64,
}

rt::forward!(num_put as Put<bool>: put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: bool) -> ostreambuf_iterator = Self::put);
rt::forward!(num_put as Put<isize>: put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: isize) -> ostreambuf_iterator = Self::put_isize);
rt::forward!(num_put as PutI64<i64>: put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: i64) -> ostreambuf_iterator = Self::put_i64);
rt::forward!(num_put as Put<usize>: put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: usize) -> ostreambuf_iterator = Self::put_usize);
rt::forward!(num_put as PutI64<u64>: put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: u64) -> ostreambuf_iterator = Self::put_u64);
rt::forward!(num_put as Put<f64>: put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: f64) -> ostreambuf_iterator = Self::put_f64);
rt::forward!(num_put as Put<Ptr<rt::c_void>>: put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: Ptr<rt::c_void>) -> ostreambuf_iterator = Self::put_void);

pub unsafe fn __pad_and_output(
    mut __s: ostreambuf_iterator,
    __ob: Ptr<i8>,
    __op: Ptr<i8>,
    __oe: Ptr<i8>,
    __iob: Ptr<ios_base>,
    __fl: i8,
) -> ostreambuf_iterator {
    if __s.__sbuf.is_null() {
        return __s;
    }
    let sz: isize = rt::ptr_diff(__oe, __ob);
    let mut ns: isize = __iob.width();
    if ns > sz {
        ns = ns.wrapping_sub(sz);
    } else {
        ns = 0;
    }
    __s = copy(__ob, __op, __s);
    if ns > 0 {
        rt::scoped!(string, sp = rt::ok!(string::with_n(ns as usize, __fl, rt::zeroed!(allocator<i8>))));
        if __s.__sbuf.sputn(sp.data_mut(), ns) != ns {
            __s.__sbuf = Ptr::null();
            return __s;
        }
    }
    __s = copy(__op, __oe, __s);
    __iob.width_with_wide(0);
    __s
}

pub unsafe fn __pad_and_output_2(
    mut __s: ostreambuf_iterator,
    __ob: Ptr<i8>,
    __op: Ptr<i8>,
    __oe: Ptr<i8>,
    __iob: Ptr<ios_base>,
    __fl: i8,
) -> ostreambuf_iterator {
    if __s.__sbuf.is_null() {
        return __s;
    }
    let sz: isize = rt::ptr_diff(__oe, __ob);
    let mut ns = __iob.width();
    if ns > sz {
        ns = ns.wrapping_sub(sz);
    } else {
        ns = 0;
    }
    __s = copy_3::<_, _, SpecializedAlgorithmStr, __unwrap_iter_impl<Ptr<i8>>>(__ob, __op, __s);
    if ns > 0 {
        rt::scoped!(string, sp = string::with_n(ns as usize, __fl, rt::zeroed!(allocator<i8>)));
        if __s.__sbuf.sputn(sp.data_mut(), ns) != ns {
            __s.__sbuf = Ptr::null();
            return __s;
        }
    }
    __s = copy_3::<_, _, SpecializedAlgorithmStr, __unwrap_iter_impl<Ptr<i8>>>(__op, __oe, __s);
    __iob.width_with_wide(0);
    __s
}
