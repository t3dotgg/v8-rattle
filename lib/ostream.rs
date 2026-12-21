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
use crate::lib::ios::{ios, ios_base, streampos};
use crate::lib::iterator::ostreambuf_iterator;
use crate::lib::locale_dir::{__pad_and_output, __pad_and_output_2, locale, num_put, use_facet_num_put};
use crate::lib::streambuf::streambuf;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::__to_unsigned_like_i32;
use crate::src::base::logging::Shl;
use crate::src::base::string_format::OpShl;
use crate::src::compiler::operator;
use crate::src::maglev::maglev_tracer;
#[cfg(feature = "v8")]
use crate::src::utils::ostreams::StdoutStream;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostream {
    pub vptr: Ptr<rt::Table>,
    pub base: ios,
}

rt::derives!(ostream, base: ios);

impl ostream {
    #[inline]
    pub unsafe fn construct_base_with_sb(&self, vtt: Ptr<Ptr<rt::Table>>, __sb: Ptr<streambuf>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
        rt::virtual_base::<Self, ios>(self.p(), -3).init(__sb);
    }

    /// 27.7.2.6 Formatted output:
    #[inline]
    pub unsafe fn shl(&self, __pf: Option<unsafe fn(*mut Self) -> *mut Self>) -> Ptr<Self> {
        Ptr::new(rt::known(__pf)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn shl_2(&self, __pf: Option<unsafe fn(*mut ios_base) -> *mut ios_base>) -> Ptr<Self> {
        rt::known(__pf)(rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
        self.p()
    }

    #[inline]
    pub unsafe fn __put_num<_Tp: Copy>(&self, __value: _Tp) -> Ptr<Self>
    where
        num_put: Put<_Tp>,
    {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
                    if s.to_bool() {
                        let facet: Ptr<num_put> = {
                            rt::temp!(t, locale);
                            use_facet_num_put({
                                getloc(t.p().raw(), rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
                                t.live()
                            })
                        };
                        if <num_put as Put<_Tp>>::put(
                            &facet,
                            ostreambuf_iterator::new(self.p()),
                            rt::virtual_base::<Self, ios_base>(self.p(), -3),
                            rt::virtual_base::<Self, ios>(self.p(), -3).fill(),
                            __value,
                        )
                        .failed()
                        {
                            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn __put_num_2<_Tp: Copy>(&self, __value: _Tp) -> Ptr<Self>
    where
        num_put: PutI64<_Tp>,
    {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
        if s.to_bool() {
            let facet: Ptr<num_put> = {
                rt::temp!(t, locale);
                getloc(t.p().raw(), rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
                use_facet_num_put(t.live())
            };
            if <num_put as PutI64<_Tp>>::put(
                &facet,
                ostreambuf_iterator::new(self.p()),
                rt::virtual_base::<Self, ios_base>(self.p(), -3),
                rt::virtual_base::<Self, ios>(self.p(), -3).fill(),
                __value,
            )
            .failed()
            {
                rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_i32(&self, __value: i32) -> Ptr<Self> {
        'tried: {
            'caught: {
                rt::tried!();
                {
                    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
                    if s.to_bool() {
                        let flags: u32 = rt::virtual_base::<Self, ios_base>(self.p(), -3).flags() & ios_base::BASEFIELD;
                        let facet: Ptr<num_put> = {
                            rt::temp!(t, locale);
                            use_facet_num_put({
                                getloc(t.p().raw(), rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
                                t.live()
                            })
                        };
                        if facet
                            .put_isize(
                                ostreambuf_iterator::new(self.p()),
                                rt::virtual_base::<Self, ios_base>(self.p(), -3),
                                rt::virtual_base::<Self, ios>(self.p(), -3).fill(),
                                if flags == ios_base::OCT || flags == ios_base::HEX {
                                    __to_unsigned_like_i32(__value) as isize
                                } else {
                                    __value as isize
                                },
                            )
                            .failed()
                        {
                            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_u32(&self, __value: u32) -> Ptr<Self> {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
        if s.to_bool() {
            let flags = rt::virtual_base::<Self, ios_base>(self.p(), -3).flags() & ios_base::BASEFIELD;
            let facet: Ptr<num_put> = {
                rt::temp!(t, locale);
                getloc(t.p().raw(), rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
                use_facet_num_put(t.live())
            };
            if facet
                .put_usize(
                    ostreambuf_iterator::new(self.p()),
                    rt::virtual_base::<Self, ios_base>(self.p(), -3),
                    rt::virtual_base::<Self, ios>(self.p(), -3).fill(),
                    if flags == ios_base::OCT || flags == ios_base::HEX { __value as usize } else { __value as usize },
                )
                .failed()
            {
                rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
    }

    pub unsafe fn destroy(&self) {
        self.destroy_base(basic_ostream_vtt.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {}

    pub unsafe fn shl_bool(&self, __n: bool) -> Ptr<Self> { self.__put_num(__n) }

    pub unsafe fn shl_i32(&self, __n: i32) -> Ptr<Self> { self.__put_num_integer_promote_i32(__n) }

    pub unsafe fn shl_u32(&self, __n: u32) -> Ptr<Self> { self.__put_num_integer_promote_u32(__n) }

    pub unsafe fn shl_isize(&self, __n: isize) -> Ptr<Self> { self.__put_num(__n) }

    pub unsafe fn shl_usize(&self, __n: usize) -> Ptr<Self> { self.__put_num(__n) }

    pub unsafe fn shl_i64(&self, __n: i64) -> Ptr<Self> { self.__put_num_2(__n) }

    pub unsafe fn shl_u64(&self, __n: u64) -> Ptr<Self> { self.__put_num_2(__n) }

    pub unsafe fn shl_f64(&self, __n: f64) -> Ptr<Self> { self.__put_num(__n) }

    pub unsafe fn shl_void(&self, __n: Ptr<rt::c_void>) -> Ptr<Self> { self.__put_num(__n) }

    pub unsafe fn flush(&self) -> Ptr<Self> {
        'tried: {
            'caught: {
                rt::tried!();
                if !rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().is_null() {
                    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
                    if s.to_bool() {
                        if rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().pubsync() == -1 {
                            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT);
                        }
                    }
                }
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {
                __set_badbit_and_consider_rethrow(rt::virtual_base::<Self, ios_base>(self.p(), -3).raw());
            }
        }
        self.p()
    }

    /// 27.7.2.5 seeks:
    #[inline]
    pub unsafe fn tellp(&self) -> streampos {
        if rt::virtual_base::<Self, ios>(self.p(), -3).fail() {
            return streampos::new(-1);
        }
        rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().pubseekoff(0, ios_base::CUR, ios_base::OUT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut ostream),
    pub delete: unsafe extern "C" fn(*mut ostream),
}

rt::forward!(ostream as Shl<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>: shl(&self, __pf: Option<unsafe fn(*mut ios_base) -> *mut ios_base>) -> Ptr<ostream> = Self::shl_2);

pub trait Put<T>: Sized {
    unsafe fn put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: T) -> ostreambuf_iterator;
}

pub trait PutI64<T>: Sized {
    unsafe fn put(&self, __s: ostreambuf_iterator, __iob: Ptr<ios_base>, __fl: i8, __v: T) -> ostreambuf_iterator;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_ostream_sentry {
    pub __ok: bool,
    pub __os: Ptr<ostream>,
}

impl basic_ostream_sentry {
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__ok }

    pub unsafe fn new(__os: Ptr<ostream>) -> Self {
        let mut this = Self { __ok: false, __os };
        if rt::virtual_base::<ostream, ios>(__os, -3).good() {
            if !rt::virtual_base::<ostream, ios>(__os, -3).tie().is_null() {
                rt::virtual_base::<ostream, ios>(__os, -3).tie().flush();
            }
            this.__ok = true;
        }
        this
    }

    pub unsafe fn destroy(&self) {
        if !rt::virtual_base::<ostream, ios>(self.__os, -3).rdbuf().is_null()
            && rt::virtual_base::<ostream, ios>(self.__os, -3).good()
            && (rt::virtual_base::<ostream, ios_base>(self.__os, -3).flags() & ios_base::UNITBUF) != 0
            && rt::uncaught_exceptions() == 0
        {
            'tried: {
                'caught: {
                    rt::tried!();
                    if rt::virtual_base::<ostream, ios>(self.__os, -3).rdbuf().pubsync() == -1 {
                        rt::virtual_base::<ostream, ios>(self.__os, -3).setstate(ios_base::BADBIT);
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
    unsafe fn destroy(this: *mut basic_ostream_sentry) { basic_ostream_sentry::destroy(&*this) }
}

rt::forward!(ostream as Shl<bool>: shl(&self, __n: bool) -> Ptr<ostream> = Self::shl_bool);
#[cfg(feature = "v8")]
rt::forward!(ostream as Shl<i16>: shl(&self, __n: i16) -> Ptr<ostream> = Self::shl_i16);
#[cfg(feature = "v8")]
rt::forward!(ostream as Shl<u16>: shl(&self, __n: u16) -> Ptr<ostream> = Self::shl_u16);
rt::forward!(ostream as Shl<i32>: shl(&self, __n: i32) -> Ptr<ostream> = Self::shl_i32);
rt::forward!(ostream as Shl<u32>: shl(&self, __n: u32) -> Ptr<ostream> = Self::shl_u32);
rt::forward!(ostream as Shl<isize>: shl(&self, __n: isize) -> Ptr<ostream> = Self::shl_isize);
rt::forward!(ostream as Shl<usize>: shl(&self, __n: usize) -> Ptr<ostream> = Self::shl_usize);
rt::forward!(ostream as Shl<i64>: shl(&self, __n: i64) -> Ptr<ostream> = Self::shl_i64);
rt::forward!(ostream as Shl<u64>: shl(&self, __n: u64) -> Ptr<ostream> = Self::shl_u64);
#[cfg(feature = "v8")]
rt::forward!(ostream as Shl<f32>: shl(&self, __n: f32) -> Ptr<ostream> = Self::shl_f32);
rt::forward!(ostream as Shl<f64>: shl(&self, __n: f64) -> Ptr<ostream> = Self::shl_f64);
rt::forward!(ostream as Shl<Ptr<rt::c_void>>: shl(&self, __n: Ptr<rt::c_void>) -> Ptr<ostream> = Self::shl_void);

pub unsafe fn print_i8(__os: Ptr<ostream>, mut __c: i8) -> Ptr<ostream> { __put_character_sequence(__os, __c.p(), 1) }

rt::forward!(Ptr<ostream> as OpShl<i8, CharTraitsI8>: op_shl(__os: Self, __c: i8) -> Self = print_i8);

pub unsafe fn print_u8(__os: Ptr<ostream>, mut __c: u8) -> Ptr<ostream> {
    __put_character_sequence(__os, __c.p().cast(), 1)
}

rt::forward!(Ptr<ostream> as OpShl<u8, CharTraitsI8>: op_shl(__os: Self, __c: u8) -> Self = print_u8);

pub unsafe fn print_str(__os: Ptr<ostream>, __str: Ptr<i8>) -> Ptr<ostream> {
    __put_character_sequence(__os, __str, CharTraitsI8::length(__str))
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<i8>, CharTraitsI8>: op_shl(__os: Self, __str: Ptr<i8>) -> Self = print_str);

#[inline]
pub unsafe fn flush(__os: Ptr<ostream>) -> Ptr<ostream> {
    __os.flush();
    __os
}

pub unsafe fn flush_plain(p0: *mut ostream) -> *mut ostream { flush(Ptr::new(p0)).raw() }

pub unsafe fn shl_4<_Stream: Copy, T: Copy, U: Copy>(__os: Ptr<_Stream>, __x: T) -> Ptr<_Stream>
where
    Ptr<ostream>: OpShl<T, U>,
{
    <Ptr<ostream> as OpShl<T, U>>::op_shl(__os.cast(), __x);
    __os
}

pub unsafe fn shl_2<_Stream: Copy, T: Copy>(__os: Ptr<_Stream>, __x: T) -> Ptr<_Stream>
where
    ostream: Shl<T>,
{
    <ostream as Shl<T>>::shl(&__os.cast::<ostream>(), __x);
    __os
}

pub unsafe fn shl<_Stream: Copy, const N: usize>(__os: Ptr<_Stream>, __x: Ptr<[i8; N]>) -> Ptr<_Stream> {
    print_str(__os.cast(), __x.cast());
    __os
}

pub unsafe fn shl_3<_Stream: Copy, T: Copy>(__os: Ptr<_Stream>, __x: T) -> Ptr<_Stream>
where
    Ptr<ostream>: operator::OpShl<T>,
{
    <Ptr<ostream> as operator::OpShl<T>>::op_shl(__os.cast(), __x);
    __os
}

#[cfg(feature = "v8")]
pub unsafe fn shl_ptr<T: Copy>(__os: Ptr<StdoutStream>, __x: Ptr<T>) -> Ptr<StdoutStream> {
    __os.cast::<ostream>().shl_void(__x.cast());
    __os
}

#[cfg(feature = "v8")]
pub unsafe fn shl_stdout_stream<_Tp: Copy, T: Copy, U: Copy>(__os: Ptr<StdoutStream>, __x: _Tp) -> Ptr<StdoutStream>
where
    Ptr<ostream>: maglev_tracer::OpShl<_Tp, T, U>,
{
    <Ptr<ostream> as maglev_tracer::OpShl<_Tp, T, U>>::op_shl(__os.cast(), __x);
    __os
}

pub unsafe fn print_string(__os: Ptr<ostream>, __str: Ptr<string>) -> Ptr<ostream> {
    __put_character_sequence(__os, __str.data(), __str.size())
}

pub unsafe fn print_string_view(__os: Ptr<ostream>, __sv: string_view) -> Ptr<ostream> {
    __put_character_sequence_2(__os, __sv.data(), __sv.size())
}

pub unsafe fn __put_character_sequence(__os: Ptr<ostream>, __str: Ptr<i8>, __len: usize) -> Ptr<ostream> {
    'tried: {
        'caught: {
            rt::tried!();
            {
                rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(__os));
                if s.to_bool() {
                    if rt::ok!(
                        __pad_and_output(
                            ostreambuf_iterator::new(__os),
                            __str,
                            if (rt::virtual_base::<ostream, ios_base>(__os, -3).flags() & ios_base::ADJUSTFIELD)
                                == ios_base::LEFT
                            {
                                __str.add(__len)
                            } else {
                                __str
                            },
                            __str.add(__len),
                            rt::virtual_base::<ostream, ios_base>(__os, -3),
                            rt::virtual_base::<ostream, ios>(__os, -3).fill()
                        ),
                        break 'caught
                    )
                    .failed()
                    {
                        rt::virtual_base::<ostream, ios>(__os, -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
                    }
                }
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught_any() {
            __set_badbit_and_consider_rethrow(rt::virtual_base::<ostream, ios_base>(__os, -3).raw());
        }
    }
    __os
}

pub unsafe fn __put_character_sequence_2(__os: Ptr<ostream>, __str: Ptr<i8>, __len: usize) -> Ptr<ostream> {
    rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(__os));
    if s.to_bool() {
        if __pad_and_output_2(
            ostreambuf_iterator::new(__os),
            __str,
            if (rt::virtual_base::<ostream, ios_base>(__os, -3).flags() & ios_base::ADJUSTFIELD) == ios_base::LEFT {
                __str.add(__len)
            } else {
                __str
            },
            __str.add(__len),
            rt::virtual_base::<ostream, ios_base>(__os, -3),
            rt::virtual_base::<ostream, ios>(__os, -3).fill(),
        )
        .failed()
        {
            rt::virtual_base::<ostream, ios>(__os, -3).setstate(ios_base::BADBIT | ios_base::FAILBIT);
        }
    }
    __os
}
