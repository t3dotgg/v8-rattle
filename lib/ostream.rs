//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h, third_party/libc++/src/include/__ostream/put_character_sequence.h

use crate::imports::{__set_badbit_and_consider_rethrow, basic_ostream_vtt, getloc};
use crate::lib::ios::{basic_ios, fpos, ios_base};
use crate::lib::iterator::ostreambuf_iterator;
use crate::lib::locale_dir::{Put, Put_2, __pad_and_output, __pad_and_output_2, locale, num_put, use_facet_i8_num_put};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::type_traits::__to_unsigned_like_i32;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::enum_set::PrintIomT5;
use crate::src::handles::handles::PrintArrayType;
#[cfg(feature = "v8")]
use crate::src::utils::ostreams::StdoutStream;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_ostream {
    pub vptr: *const rt::Table,
    pub base: basic_ios,
}

impl basic_ostream {
    #[inline]
    pub unsafe fn construct_base_with_sb(this: *mut Self, vtt: *const *const rt::Table, __sb: *mut basic_streambuf) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
        basic_ios::init(rt::virtual_base::<Self, basic_ios>(this, -3), __sb);
    }

    /// 27.7.2.6 Formatted output:
    #[inline]
    pub unsafe fn shl(this: *mut Self, __pf: Option<unsafe fn(*mut Self) -> *mut Self>) -> *mut Self {
        rt::known(__pf)(this)
    }

    #[inline]
    pub unsafe fn shl_2(this: *mut Self, __pf: Option<unsafe fn(*mut ios_base) -> *mut ios_base>) -> *mut Self {
        rt::known(__pf)(rt::virtual_base::<Self, ios_base>(this, -3));
        this
    }

    #[inline]
    pub unsafe fn __put_num<_Tp: Copy>(this: *mut Self, __value: _Tp) -> *mut Self
    where
        num_put: Put<_Tp>,
    {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
                    if basic_ostream_sentry::to_bool(&raw const s) {
                        let facet: *const num_put = {
                            rt::temp!(t, locale);
                            use_facet_i8_num_put({
                                getloc(t.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t.live()
                            })
                        };
                        if <num_put as Put<_Tp>>::put(
                            facet,
                            ostreambuf_iterator::new(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            basic_ios::fill(rt::virtual_base::<Self, basic_ios>(this, -3)),
                            __value,
                        )
                        .failed()
                        {
                            basic_ios::setstate(
                                rt::virtual_base::<Self, basic_ios>(this, -3),
                                ios_base::BADBIT | ios_base::FAILBIT,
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
    pub unsafe fn __put_num_2<_Tp: Copy>(this: *mut Self, __value: _Tp) -> *mut Self
    where
        num_put: Put_2<_Tp>,
    {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
        if basic_ostream_sentry::to_bool(&raw const s) {
            let facet: *const num_put = {
                rt::temp!(t, locale);
                getloc(t.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_i8_num_put(t.live())
            };
            if <num_put as Put_2<_Tp>>::put(
                facet,
                ostreambuf_iterator::new(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                basic_ios::fill(rt::virtual_base::<Self, basic_ios>(this, -3)),
                __value,
            )
            .failed()
            {
                basic_ios::setstate(
                    rt::virtual_base::<Self, basic_ios>(this, -3),
                    ios_base::BADBIT | ios_base::FAILBIT,
                );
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
                    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
                    if basic_ostream_sentry::to_bool(&raw const s) {
                        let flags: u32 =
                            ios_base::flags(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::BASEFIELD;
                        let facet: *const num_put = {
                            rt::temp!(t, locale);
                            use_facet_i8_num_put({
                                getloc(t.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                                t.live()
                            })
                        };
                        if num_put::put_isize(
                            facet,
                            ostreambuf_iterator::new(this),
                            rt::virtual_base::<Self, ios_base>(this, -3),
                            basic_ios::fill(rt::virtual_base::<Self, basic_ios>(this, -3)),
                            if flags == ios_base::OCT || flags == ios_base::HEX {
                                __to_unsigned_like_i32(__value) as isize
                            } else {
                                __value as isize
                            },
                        )
                        .failed()
                        {
                            basic_ios::setstate(
                                rt::virtual_base::<Self, basic_ios>(this, -3),
                                ios_base::BADBIT | ios_base::FAILBIT,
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
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
        if basic_ostream_sentry::to_bool(&raw const s) {
            let flags = ios_base::flags(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::BASEFIELD;
            let facet: *const num_put = {
                rt::temp!(t, locale);
                getloc(t.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_i8_num_put(t.live())
            };
            if num_put::put_usize(
                facet,
                ostreambuf_iterator::new(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                basic_ios::fill(rt::virtual_base::<Self, basic_ios>(this, -3)),
                if flags == ios_base::OCT || flags == ios_base::HEX { __value as usize } else { __value as usize },
            )
            .failed()
            {
                basic_ios::setstate(
                    rt::virtual_base::<Self, basic_ios>(this, -3),
                    ios_base::BADBIT | ios_base::FAILBIT,
                );
            }
        }
        this
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_ostream_vtt.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {}

    pub unsafe fn shl_bool(this: *mut Self, __n: bool) -> *mut Self { Self::__put_num::<bool>(this, __n) }

    pub unsafe fn shl_i32(this: *mut Self, __n: i32) -> *mut Self { Self::__put_num_integer_promote_i32(this, __n) }

    pub unsafe fn shl_u32(this: *mut Self, __n: u32) -> *mut Self { Self::__put_num_integer_promote_u32(this, __n) }

    pub unsafe fn shl_isize(this: *mut Self, __n: isize) -> *mut Self { Self::__put_num::<isize>(this, __n) }

    pub unsafe fn shl_usize(this: *mut Self, __n: usize) -> *mut Self { Self::__put_num::<usize>(this, __n) }

    pub unsafe fn shl_i64(this: *mut Self, __n: i64) -> *mut Self { Self::__put_num_2::<i64>(this, __n) }

    pub unsafe fn shl_u64(this: *mut Self, __n: u64) -> *mut Self { Self::__put_num_2::<u64>(this, __n) }

    pub unsafe fn shl_f64(this: *mut Self, __n: f64) -> *mut Self { Self::__put_num::<f64>(this, __n) }

    pub unsafe fn shl_void(this: *mut Self, __n: *const rt::c_void) -> *mut Self {
        Self::__put_num::<*const rt::c_void>(this, __n)
    }

    pub unsafe fn flush(this: *mut Self) -> *mut Self {
        'tried: {
            'caught: {
                rt::tried!();
                if !basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)).is_null() {
                    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
                    if basic_ostream_sentry::to_bool(&raw const s) {
                        if basic_streambuf::pubsync(basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)))
                            == -1
                        {
                            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::BADBIT);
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

    /// 27.7.2.5 seeks:
    #[inline]
    pub unsafe fn tellp(this: *mut Self) -> fpos {
        if basic_ios::fail(rt::virtual_base::<Self, basic_ios>(this, -3)) {
            return fpos::new(-1);
        }
        basic_streambuf::pubseekoff(
            basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)),
            0,
            ios_base::CUR,
            ios_base::OUT,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicOstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut basic_ostream),
    pub delete: unsafe extern "C" fn(*mut basic_ostream),
}

pub trait Shl<T>: Sized {
    unsafe fn shl(this: *mut basic_ostream, __pf: T) -> *mut basic_ostream;
}

impl Shl<Option<unsafe fn(*mut ios_base) -> *mut ios_base>> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __pf: Option<unsafe fn(*mut ios_base) -> *mut ios_base>) -> *mut Self {
        basic_ostream::shl_2(this, __pf)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_ostream_sentry {
    pub __ok: bool,
    pub __os: *mut basic_ostream,
}

impl basic_ostream_sentry {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).__ok }

    pub unsafe fn new(__os: *mut basic_ostream) -> Self {
        let mut this = Self { __ok: false, __os };
        if basic_ios::good(rt::virtual_base_const::<basic_ostream, basic_ios>(__os, -3)) {
            if !basic_ios::tie(rt::virtual_base_const::<basic_ostream, basic_ios>(__os, -3)).is_null() {
                basic_ostream::flush(basic_ios::tie(rt::virtual_base_const::<basic_ostream, basic_ios>(__os, -3)));
            }
            this.__ok = true;
        }
        this
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !basic_ios::rdbuf(rt::virtual_base_const::<basic_ostream, basic_ios>((*this).__os, -3)).is_null()
            && basic_ios::good(rt::virtual_base_const::<basic_ostream, basic_ios>((*this).__os, -3))
            && (ios_base::flags(rt::virtual_base_const::<basic_ostream, ios_base>((*this).__os, -3))
                & ios_base::UNITBUF)
                != 0
            && rt::uncaught_exceptions() == 0
        {
            'tried: {
                'caught: {
                    rt::tried!();
                    if basic_streambuf::pubsync(basic_ios::rdbuf(rt::virtual_base_const::<basic_ostream, basic_ios>(
                        (*this).__os,
                        -3,
                    ))) == -1
                    {
                        basic_ios::setstate(
                            rt::virtual_base::<basic_ostream, basic_ios>((*this).__os, -3),
                            ios_base::BADBIT,
                        );
                    }
                    break 'tried;
                }
                if let Some(caught) = rt::caught_any() {}
            }
        }
    }
}

impl rt::Destroy for basic_ostream_sentry {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_ostream_sentry) { basic_ostream_sentry::destroy(this) }
}

impl Shl<bool> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: bool) -> *mut Self { basic_ostream::shl_bool(this, __n) }
}

#[cfg(feature = "v8")]
impl Shl<i16> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: i16) -> *mut Self { basic_ostream::shl_i16(this, __n) }
}

#[cfg(feature = "v8")]
impl Shl<u16> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: u16) -> *mut Self { basic_ostream::shl_u16(this, __n) }
}

impl Shl<i32> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: i32) -> *mut Self { basic_ostream::shl_i32(this, __n) }
}

impl Shl<u32> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: u32) -> *mut Self { basic_ostream::shl_u32(this, __n) }
}

impl Shl<isize> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: isize) -> *mut Self { basic_ostream::shl_isize(this, __n) }
}

impl Shl<usize> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: usize) -> *mut Self { basic_ostream::shl_usize(this, __n) }
}

impl Shl<i64> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: i64) -> *mut Self { basic_ostream::shl_i64(this, __n) }
}

impl Shl<u64> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: u64) -> *mut Self { basic_ostream::shl_u64(this, __n) }
}

#[cfg(feature = "v8")]
impl Shl<f32> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: f32) -> *mut Self { basic_ostream::shl_f32(this, __n) }
}

impl Shl<f64> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: f64) -> *mut Self { basic_ostream::shl_f64(this, __n) }
}

impl Shl<*const rt::c_void> for basic_ostream {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, __n: *const rt::c_void) -> *mut Self { basic_ostream::shl_void(this, __n) }
}

pub unsafe fn print_i8(__os: *mut basic_ostream, __c: i8) -> *mut basic_ostream {
    __put_character_sequence(__os, &raw const __c, 1)
}

impl PrintArrayType<i8, CharTraitsI8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(__os: Self, __c: i8) -> Self { print_i8(__os, __c) }
}

pub unsafe fn print_u8(__os: *mut basic_ostream, mut __c: u8) -> *mut basic_ostream {
    __put_character_sequence(__os, &raw mut __c as *const i8, 1)
}

impl PrintArrayType<u8, CharTraitsI8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(__os: Self, __c: u8) -> Self { print_u8(__os, __c) }
}

pub unsafe fn print_str(__os: *mut basic_ostream, __str: *const i8) -> *mut basic_ostream {
    __put_character_sequence(__os, __str, CharTraitsI8::length(__str))
}

impl PrintArrayType<*const i8, CharTraitsI8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(__os: Self, __str: *const i8) -> Self { print_str(__os, __str) }
}

#[inline]
pub unsafe fn flush(__os: *mut basic_ostream) -> *mut basic_ostream {
    basic_ostream::flush(__os);
    __os
}

pub unsafe fn shl_2<_Stream: Copy, T: Copy, U: Copy>(__os: *mut _Stream, __x: T) -> *mut _Stream
where
    *mut basic_ostream: PrintArrayType<T, U>,
{
    <*mut basic_ostream as PrintArrayType<T, U>>::print_array_type(__os as *mut basic_ostream, __x);
    __os
}

pub unsafe fn shl_3<_Stream: Copy, T: Copy>(__os: *mut _Stream, __x: T) -> *mut _Stream
where
    basic_ostream: Shl<T>,
{
    <basic_ostream as Shl<T>>::shl(__os as *mut basic_ostream, __x);
    __os
}

pub unsafe fn shl<_Stream: Copy, const N: usize>(__os: *mut _Stream, __x: *const [i8; N]) -> *mut _Stream {
    print_str(__os as *mut basic_ostream, __x as *const i8);
    __os
}

pub unsafe fn shl_4<_Stream: Copy, T: Copy>(__os: *mut _Stream, __x: T) -> *mut _Stream
where
    *mut basic_ostream: PrintOpcode<T>,
{
    <*mut basic_ostream as PrintOpcode<T>>::print_opcode(__os as *mut basic_ostream, __x);
    __os
}

#[cfg(feature = "v8")]
pub unsafe fn shl_stdout_stream<_Tp: Copy, T: Copy, U: Copy>(__os: *mut StdoutStream, __x: _Tp) -> *mut StdoutStream
where
    *mut basic_ostream: PrintIomT5<_Tp, T, U>,
{
    <*mut basic_ostream as PrintIomT5<_Tp, T, U>>::print___iom_t5(__os as *mut basic_ostream, __x);
    __os
}

#[cfg(feature = "v8")]
pub unsafe fn shl_ptr<T: Copy>(__os: *mut StdoutStream, __x: *mut T) -> *mut StdoutStream {
    basic_ostream::shl_void(__os as *mut basic_ostream, __x as *const rt::c_void);
    __os
}

pub unsafe fn print_string(__os: *mut basic_ostream, __str: *const basic_string<i8>) -> *mut basic_ostream {
    __put_character_sequence(__os, <basic_string<i8>>::data(__str), <basic_string<i8>>::size(__str))
}

pub unsafe fn print_string_view(
    __os: *mut basic_ostream,
    __sv: basic_string_view<i8, CharTraitsI8>,
) -> *mut basic_ostream {
    __put_character_sequence_2(__os, __sv.data(), __sv.size())
}

pub unsafe fn __put_character_sequence(__os: *mut basic_ostream, __str: *const i8, __len: usize) -> *mut basic_ostream {
    'tried: {
        'caught: {
            rt::tried!();
            {
                rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(__os));
                if basic_ostream_sentry::to_bool(&raw const s) {
                    if rt::ok!(
                        __pad_and_output(
                            ostreambuf_iterator::new(__os),
                            __str,
                            if (ios_base::flags(rt::virtual_base_const::<basic_ostream, ios_base>(__os, -3))
                                & ios_base::ADJUSTFIELD)
                                == ios_base::LEFT
                            {
                                __str.add(__len)
                            } else {
                                __str
                            },
                            __str.add(__len),
                            rt::virtual_base::<basic_ostream, ios_base>(__os, -3),
                            basic_ios::fill(rt::virtual_base_const::<basic_ostream, basic_ios>(__os, -3))
                        ),
                        break 'caught
                    )
                    .failed()
                    {
                        basic_ios::setstate(
                            rt::virtual_base::<basic_ostream, basic_ios>(__os, -3),
                            ios_base::BADBIT | ios_base::FAILBIT,
                        );
                    }
                }
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught_any() {
            __set_badbit_and_consider_rethrow(rt::virtual_base::<basic_ostream, ios_base>(__os, -3));
        }
    }
    __os
}

pub unsafe fn __put_character_sequence_2(
    __os: *mut basic_ostream,
    __str: *const i8,
    __len: usize,
) -> *mut basic_ostream {
    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(__os));
    if basic_ostream_sentry::to_bool(&raw const s) {
        if __pad_and_output_2(
            ostreambuf_iterator::new(__os),
            __str,
            if (ios_base::flags(rt::virtual_base_const::<basic_ostream, ios_base>(__os, -3)) & ios_base::ADJUSTFIELD)
                == ios_base::LEFT
            {
                __str.add(__len)
            } else {
                __str
            },
            __str.add(__len),
            rt::virtual_base::<basic_ostream, ios_base>(__os, -3),
            basic_ios::fill(rt::virtual_base_const::<basic_ostream, basic_ios>(__os, -3)),
        )
        .failed()
        {
            basic_ios::setstate(
                rt::virtual_base::<basic_ostream, basic_ios>(__os, -3),
                ios_base::BADBIT | ios_base::FAILBIT,
            );
        }
    }
    __os
}
