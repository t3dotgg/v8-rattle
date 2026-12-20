//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::copies::lib::__locale_dir::num::num_put_i8;
use crate::imports::{__set_badbit_and_consider_rethrow, getloc, ostream_VTT};
use crate::lib::__ios::fpos::streampos;
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__locale_dir::locale::{locale, use_facet_num_put_i8};
use crate::lib::__ostream::put_character_sequence::{
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b,
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::make_unsigned::__to_unsigned_like_i32;
use crate::lib::ios::{ios, ios_TYPE_INFO, ios_base};
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostream_vtable {
    pub destroy: unsafe extern "C" fn(*mut ostream),
    pub delete: unsafe extern "C" fn(*mut ostream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostream {
    pub vptr: *const rt::Table,
    pub base: ios,
}

pub static ostream_TYPE_INFO: rt::Const<rt::TypeInfo<rt::Bases<1>>> = rt::Const::new(rt::TypeInfo::with_bases(
    c"NSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE",
    0,
    [rt::BaseInfo::virtual_at(ios_TYPE_INFO.p() as *const rt::TypeInfo, -24, true)],
));

impl ostream {
    #[inline]
    pub unsafe fn ctor_base_streambuf_ptr(this: *mut Self, vtt: *const *const rt::Table, __sb: *mut streambuf) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
        ios::init(rt::virtual_base::<Self, ios>(this, -3), __sb);
    }

    // 27.7.2.6 Formatted output:
    #[inline]
    pub unsafe fn __Cr_op_shl_fn_54236(this: *mut Self, __pf: Option<unsafe fn(*mut Self) -> *mut Self>) -> *mut Self {
        rt::known(__pf)(this)
    }

    #[inline]
    pub unsafe fn __Cr_op_shl_fn_912af(
        this: *mut Self,
        __pf: Option<unsafe fn(*mut ios_base) -> *mut ios_base>,
    ) -> *mut Self {
        rt::known(__pf)(rt::virtual_base::<Self, ios_base>(this, -3));
        this
    }

    #[inline]
    pub unsafe fn __put_num_bool(this: *mut Self, __value: bool) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    let mut s = ostream_sentry::new(this);
                    let ___s = rt::guard(&raw mut s);
                    if ostream_sentry::to_bool(&raw const s) {
                        let facet: *const num_put_i8 = {
                            rt::temp!(t_1, locale);
                            use_facet_num_put_i8({
                                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t_1.live()
                            })
                        };
                        if num_put_i8::put_bool(
                            facet,
                            ostreambuf_iterator_i8::__Cr_new_ostream_ref_13bf8(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                            __value,
                        )
                        .__Cr_failed_const_ac658()
                        {
                            ios::setstate(
                                rt::virtual_base::<Self, ios>(this, -3),
                                ios_base::badbit | ios_base::failbit,
                            );
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(this, -3));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_const_void_ptr(this: *mut Self, __value: *const rt::c_void) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    let mut s = ostream_sentry::new(this);
                    let ___s = rt::guard(&raw mut s);
                    if ostream_sentry::to_bool(&raw const s) {
                        let facet: *const num_put_i8 = {
                            rt::temp!(t_1, locale);
                            use_facet_num_put_i8({
                                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t_1.live()
                            })
                        };
                        if num_put_i8::put_void_ptr(
                            facet,
                            ostreambuf_iterator_i8::__Cr_new_ostream_ref_13bf8(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                            __value,
                        )
                        .__Cr_failed_const_ac658()
                        {
                            ios::setstate(
                                rt::virtual_base::<Self, ios>(this, -3),
                                ios_base::badbit | ios_base::failbit,
                            );
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(this, -3));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_f64(this: *mut Self, __value: f64) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    let mut s = ostream_sentry::new(this);
                    let ___s = rt::guard(&raw mut s);
                    if ostream_sentry::to_bool(&raw const s) {
                        let facet: *const num_put_i8 = {
                            rt::temp!(t_1, locale);
                            use_facet_num_put_i8({
                                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t_1.live()
                            })
                        };
                        if num_put_i8::put(
                            facet,
                            ostreambuf_iterator_i8::__Cr_new_ostream_ref_13bf8(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                            __value,
                        )
                        .__Cr_failed_const_ac658()
                        {
                            ios::setstate(
                                rt::virtual_base::<Self, ios>(this, -3),
                                ios_base::badbit | ios_base::failbit,
                            );
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(this, -3));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_i64(this: *mut Self, __value: i64) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let ___s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let facet: *const num_put_i8 = {
                rt::temp!(t_1, locale);
                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_num_put_i8(t_1.live())
            };
            if num_put_i8::put_i64(
                facet,
                ostreambuf_iterator_i8::__Cr_new_ostream_ref_ad9a7(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                __value,
            )
            .__Cr_failed_const_2c0d6()
            {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit | ios_base::failbit);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_isize(this: *mut Self, __value: isize) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    let mut s = ostream_sentry::new(this);
                    let ___s = rt::guard(&raw mut s);
                    if ostream_sentry::to_bool(&raw const s) {
                        let facet: *const num_put_i8 = {
                            rt::temp!(t_1, locale);
                            use_facet_num_put_i8({
                                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t_1.live()
                            })
                        };
                        if num_put_i8::put_isize(
                            facet,
                            ostreambuf_iterator_i8::__Cr_new_ostream_ref_13bf8(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                            __value,
                        )
                        .__Cr_failed_const_ac658()
                        {
                            ios::setstate(
                                rt::virtual_base::<Self, ios>(this, -3),
                                ios_base::badbit | ios_base::failbit,
                            );
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(this, -3));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_u64(this: *mut Self, __value: u64) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let ___s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let facet: *const num_put_i8 = {
                rt::temp!(t_1, locale);
                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_num_put_i8(t_1.live())
            };
            if num_put_i8::put_u64(
                facet,
                ostreambuf_iterator_i8::__Cr_new_ostream_ref_ad9a7(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                __value,
            )
            .__Cr_failed_const_2c0d6()
            {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit | ios_base::failbit);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_usize(this: *mut Self, __value: usize) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    let mut s = ostream_sentry::new(this);
                    let ___s = rt::guard(&raw mut s);
                    if ostream_sentry::to_bool(&raw const s) {
                        let facet: *const num_put_i8 = {
                            rt::temp!(t_1, locale);
                            use_facet_num_put_i8({
                                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t_1.live()
                            })
                        };
                        if num_put_i8::put_usize(
                            facet,
                            ostreambuf_iterator_i8::__Cr_new_ostream_ref_13bf8(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                            __value,
                        )
                        .__Cr_failed_const_ac658()
                        {
                            ios::setstate(
                                rt::virtual_base::<Self, ios>(this, -3),
                                ios_base::badbit | ios_base::failbit,
                            );
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(this, -3));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_i32(this: *mut Self, __value: i32) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    let mut s = ostream_sentry::new(this);
                    let ___s = rt::guard(&raw mut s);
                    if ostream_sentry::to_bool(&raw const s) {
                        let flags: u32 =
                            ios_base::flags_const(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::basefield;
                        let facet: *const num_put_i8 = {
                            rt::temp!(t_1, locale);
                            use_facet_num_put_i8({
                                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t_1.live()
                            })
                        };
                        if num_put_i8::put_isize(
                            facet,
                            ostreambuf_iterator_i8::__Cr_new_ostream_ref_13bf8(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                            if flags == ios_base::oct || flags == ios_base::hex {
                                __to_unsigned_like_i32(__value) as isize
                            } else {
                                __value as isize
                            },
                        )
                        .__Cr_failed_const_ac658()
                        {
                            ios::setstate(
                                rt::virtual_base::<Self, ios>(this, -3),
                                ios_base::badbit | ios_base::failbit,
                            );
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(this, -3));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_u32(this: *mut Self, __value: u32) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let ___s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            let flags: u32 = ios_base::flags_const(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::basefield;
            let facet: *const num_put_i8 = {
                rt::temp!(t_1, locale);
                getloc(t_1.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_num_put_i8(t_1.live())
            };
            if num_put_i8::put_usize(
                facet,
                ostreambuf_iterator_i8::__Cr_new_ostream_ref_ad9a7(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                ios::fill_const(rt::virtual_base::<Self, ios>(this, -3)),
                if flags == ios_base::oct || flags == ios_base::hex { __value as usize } else { __value as usize },
            )
            .__Cr_failed_const_2c0d6()
            {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit | ios_base::failbit);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostream_sentry {
    pub __ok_: bool,
    pub __os_: *mut ostream,
}

impl rt::Destroy for ostream_sentry {
    #[inline(always)]
    unsafe fn destroy(this: *mut ostream_sentry) { ostream_sentry::dtor(this) }
}

impl ostream_sentry {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).__ok_ }

    pub unsafe fn new(__os: *mut ostream) -> Self {
        let mut this = Self { __ok_: false, __os_: __os };
        if ios::good(rt::virtual_base_const::<ostream, ios>(__os, -3)) {
            if !ios::tie(rt::virtual_base_const::<ostream, ios>(__os, -3)).is_null() {
                ostream::flush(ios::tie(rt::virtual_base_const::<ostream, ios>(__os, -3)));
            }
            this.__ok_ = true;
        }
        this
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !ios::rdbuf(rt::virtual_base_const::<ostream, ios>((*this).__os_, -3)).is_null()
            && ios::good(rt::virtual_base_const::<ostream, ios>((*this).__os_, -3))
            && (ios_base::flags_const(rt::virtual_base_const::<ostream, ios_base>((*this).__os_, -3))
                & ios_base::unitbuf)
                != 0
            && rt::uncaught_exceptions() == 0
        {
            'tried: {
                'caught: {
                    rt::tried!();
                    if streambuf::pubsync(ios::rdbuf(rt::virtual_base_const::<ostream, ios>((*this).__os_, -3))) == -1 {
                        ios::setstate(rt::virtual_base::<ostream, ios>((*this).__os_, -3), ios_base::badbit);
                    }
                    break 'tried;
                }
                if let Some(caught) = rt::caught_any() {}
            }
        }
    }
}

impl ostream {
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, ostream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(8) as *mut ios);
    }

    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {}

    pub unsafe fn op_shl_bool(this: *mut Self, __n: bool) -> *mut Self { Self::__put_num_bool(this, __n) }

    pub unsafe fn op_shl_i32(this: *mut Self, __n: i32) -> *mut Self { Self::__put_num_integer_promote_i32(this, __n) }

    pub unsafe fn op_shl_u32(this: *mut Self, __n: u32) -> *mut Self { Self::__put_num_integer_promote_u32(this, __n) }

    pub unsafe fn op_shl_isize(this: *mut Self, __n: isize) -> *mut Self { Self::__put_num_isize(this, __n) }

    pub unsafe fn op_shl_usize(this: *mut Self, __n: usize) -> *mut Self { Self::__put_num_usize(this, __n) }

    pub unsafe fn op_shl_i64(this: *mut Self, __n: i64) -> *mut Self { Self::__put_num_i64(this, __n) }

    pub unsafe fn op_shl_u64(this: *mut Self, __n: u64) -> *mut Self { Self::__put_num_u64(this, __n) }

    pub unsafe fn op_shl_f64(this: *mut Self, __n: f64) -> *mut Self { Self::__put_num_f64(this, __n) }

    pub unsafe fn op_shl_void_ptr(this: *mut Self, __n: *const rt::c_void) -> *mut Self {
        Self::__put_num_const_void_ptr(this, __n)
    }
}

pub unsafe fn op_shl_char_traits_i8(__os: *mut ostream, __c: i8) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b(__os, &raw const __c, 1)
}

pub unsafe fn op_shl_char_traits_i8_u8(__os: *mut ostream, mut __c: u8) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b(
        __os,
        &raw mut __c as *const i8,
        1,
    )
}

pub unsafe fn op_shl_char_traits_i8_i8_ptr(__os: *mut ostream, __str: *const i8) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b(
        __os,
        __str,
        char_traits_i8::__Cr_length_i8_ptr_3c4ac(__str),
    )
}

impl ostream {
    pub unsafe fn flush(this: *mut Self) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                if !ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)).is_null() {
                    let mut s = ostream_sentry::new(this);
                    let ___s = rt::guard(&raw mut s);
                    if ostream_sentry::to_bool(&raw const s) {
                        if streambuf::pubsync(ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3))) == -1 {
                            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit);
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(this, -3));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn tellp(this: *mut Self) -> streampos {
        if ios::fail(rt::virtual_base::<Self, ios>(this, -3)) {
            return streampos::new(-1);
        }
        streambuf::pubseekoff(ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)), 0, ios_base::cur, ios_base::out)
    }
}

#[inline]
pub unsafe fn flush_i8_char_traits_i8(__os: *mut ostream) -> *mut ostream {
    ostream::flush(__os);
    __os
}

pub unsafe fn op_shl_i8_char_traits_i8_allocator_i8(__os: *mut ostream, __str: *const string) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b(
        __os,
        string::data_const(__str),
        string::size(__str),
    )
}

pub unsafe fn op_shl_i8_char_traits_i8(__os: *mut ostream, __sv: string_view) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99(
        __os,
        __sv.__Cr_data_const_6cc5d(),
        __sv.__Cr_size_const_ed89c(),
    )
}
