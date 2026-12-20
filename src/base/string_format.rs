// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::lib::array::array;
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleFormattedStringPart, TupleI8Array, TupleI8ArrayI8, TupleI8ArrayI8Usize_2, TupleI8ArrayI8Usize_3,
    TupleI8ArrayI8Usize_8, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4, make_tuple_13, tuple, tuple_0, tuple_1, tuple_2_3,
    tuple_4, tuple_5, tuple_cat,
};
use crate::lib::utility::{__integer_sequence, __integer_sequence_2};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::OS;
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::lib::tuple::{tuple_cat_tuple, tuple_cat_tuple_tuple, tuple_cat_tuple_tuple_2, tuple_cat_tuple_tuple_3};
#[cfg(feature = "v8")]
use crate::src::copies::base::string_format::{
    FORMATTED_STRING_FORMAT_USIZE_I8, FORMATTED_STRING_FORMAT_USIZE_I8_2, FORMATTED_STRING_FORMAT_USIZE_I8_3,
    FORMATTED_STRING_FORMAT_USIZE_I8_4, FORMATTED_STRING_FORMAT_USIZE_I8_5, FORMATTED_STRING_FORMAT_USIZE_I8_6,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::{__integer_sequence_3, __integer_sequence_4};

/// Use a single implementation for all integral types; this avoids hassle with
/// int32_t, int64_t, long, long long sometimes being the same types and
/// sometimes not, depending on the platform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringPart<T> {
    pub value: T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringPartI8<T> {
    pub value: *const i8,
    pub _of: std::marker::PhantomData<T>,
}

pub unsafe fn print_formatted_string_to_array<const N: usize, const M: usize, const K: usize, const MAX_LEN: i32>(
    parts: FormattedStringPartI8<[i8; N]>,
    parts_2: FormattedStringPart<usize>,
    parts_3: FormattedStringPartI8<[i8; M]>,
) -> array<i8, K>
where
    FormattedString<tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<usize>, FormattedStringPartI8<[i8; M]>>>:
        Format,
{
    rt::local!(message, array<i8, K>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, K>::data_mut(message),
        K,
        (*<FormattedString<
            tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<usize>, FormattedStringPartI8<[i8; M]>>,
        > as Format>::value()
        .p())
        .data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    check!(characters >= 0 && characters < MAX_LEN, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_usize<
    const N: usize,
    const M: usize,
    const K: usize,
    const MAX_LEN: i32,
>(
    parts: FormattedStringPartI8<[i8; N]>,
    parts_2: FormattedStringPart<usize>,
    parts_3: FormattedStringPartI8<[i8; M]>,
    parts_4: FormattedStringPart<usize>,
    parts_5: FormattedStringPartI8<[i8; 2]>,
) -> array<i8, K>
where
    FormattedString<
        tuple_5<
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 2]>,
        >,
    >: Format_2,
{
    rt::local!(message, array<i8, K>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, K>::data_mut(message),
        K,
        (*<FormattedString<
            tuple_5<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<usize>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<usize>,
                FormattedStringPartI8<[i8; 2]>,
            >,
        > as Format_2>::value()
        .p())
        .data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    check!(characters >= 0 && characters < MAX_LEN, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub trait Format: Sized {
    unsafe fn value() -> &'static rt::Const<string_view>;
}

pub trait Format_2: Sized {
    unsafe fn value() -> &'static rt::Const<string_view>;
}

/// `FormattedString` allows to format strings with statically known number and
/// type of constituents.
/// The class stores all values that should be printed, and generates the final
/// string via `sn_print_f` into a `std::array`, without any dynamic memory
/// allocation. The format string is computed statically.
/// This makes this class not only very performant, but also suitable for
/// situations where we do not want to perform any memory allocation (like for
/// reporting OOM or fatal errors).
///
/// Use like this:
///   auto message = FormattedString{} << "Cannot allocate " << size << " bytes";
///   V8::fatal_process_out_of_memory(nullptr, message.print_to_array().data());
///
/// This code is compiled into the equivalent of
///   std::array<char, 34> message_arr;
///   int chars = sn_print_f(message_arr.data(), 34, "%s%d%s", "Cannot allocate ",
///                        size, " bytes");
///   CHECK(chars >= 0 && chars < 34);
///   V8::fatal_process_out_of_memory(nullptr, message_arr.data());
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString<T> {
    pub parts: T,
}

impl FormattedString<tuple_0> {
    /// Add one more part to the FormattedString. Only allowed on r-value ref (i.e.
    /// temporary object) to avoid misuse like `FormattedString<> str; str << 3;`
    /// instead of `auto str = FormattedString{} << 3;`.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shl_i8<const N: usize>(
        this: *const Self,
        t: *const [i8; N],
    ) -> FormattedString<TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>> {
        FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>>::with_parts(tuple_cat::<
            tuple_0,
            *mut TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            FormattedStringPartI8<[i8; N]>,
            __integer_sequence,
            *const tuple_0,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            (),
            (),
            (),
            (),
        >(
            (*this).parts,
            &mut make_tuple_13::<
                FormattedStringPartI8<[i8; N]>,
                TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
                FormattedStringPartI8<[i8; N]>,
            >(FormattedStringPartI8::<[i8; N]> {
                value: t as *const i8,
                _of: std::marker::PhantomData,
            }),
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn shl<T: Copy>(
        this: *const Self,
        t: T,
    ) -> FormattedString<TupleFormattedStringPart<FormattedStringPart<T>>> {
        FormattedString::<TupleFormattedStringPart<FormattedStringPart<T>>>::with_parts(tuple_cat::<
            tuple_0,
            *mut TupleFormattedStringPart<FormattedStringPart<T>>,
            TupleFormattedStringPart<FormattedStringPart<T>>,
            FormattedStringPart<T>,
            __integer_sequence,
            *const tuple_0,
            TupleFormattedStringPart<FormattedStringPart<T>>,
            (),
            (),
            (),
            (),
        >(
            (*this).parts,
            &mut make_tuple_13::<
                FormattedStringPart<T>,
                TupleFormattedStringPart<FormattedStringPart<T>>,
                FormattedStringPart<T>,
            >(FormattedStringPart::<T> { value: t }),
        ))
    }
}

impl<const N: usize, Ts1: Copy, const M: usize>
    FormattedString<
        tuple_4<
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<usize>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shl(
        this: *const Self,
        t: *const [i8; 2],
    ) -> FormattedString<
        tuple_5<
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 2]>,
        >,
    > {
        FormattedString::<
            tuple_5<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<Ts1>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<usize>,
                FormattedStringPartI8<[i8; 2]>,
            >,
        >::with_parts(tuple_cat_tuple_tuple_2::<
            *const tuple_4<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<Ts1>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<usize>,
            >,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; 2]>>,
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 2]>,
            *const FormattedStringPartI8<[i8; N]>,
            *const FormattedStringPart<Ts1>,
            *const FormattedStringPartI8<[i8; M]>,
            *const FormattedStringPart<usize>,
            __integer_sequence_4,
            *const tuple_4<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<Ts1>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<usize>,
            >,
            (),
            (),
            (),
            (),
        >(
            &raw const (*this).parts,
            &mut make_tuple_13::<
                FormattedStringPartI8<[i8; 2]>,
                TupleI8ArrayI8<FormattedStringPartI8<[i8; 2]>>,
                FormattedStringPartI8<[i8; 2]>,
            >(FormattedStringPartI8::<[i8; 2]> {
                value: t as *const i8,
                _of: std::marker::PhantomData,
            }),
        ))
    }
}

impl<const N: usize, Ts1: Copy, const M: usize>
    FormattedString<tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shl<T: Copy>(
        this: *const Self,
        t: T,
    ) -> FormattedString<
        tuple_4<
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<T>,
        >,
    > {
        FormattedString::<
            tuple_4<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<Ts1>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<T>,
            >,
        >::with_parts(tuple_cat_tuple::<
            *const tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>>,
            TupleFormattedStringPart<FormattedStringPart<T>>,
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<T>,
            *const FormattedStringPartI8<[i8; N]>,
            *const FormattedStringPart<Ts1>,
            *const FormattedStringPartI8<[i8; M]>,
            __integer_sequence_3,
            *const tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>>,
            TupleFormattedStringPart<FormattedStringPart<T>>,
            (),
            (),
            (),
            (),
        >(
            &raw const (*this).parts,
            &mut make_tuple_13::<
                FormattedStringPart<T>,
                TupleFormattedStringPart<FormattedStringPart<T>>,
                FormattedStringPart<T>,
            >(FormattedStringPart::<T> { value: t }),
        ))
    }
}

impl<const N: usize, Ts1: Copy>
    FormattedString<TupleI8Array<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shl<const M: usize>(
        this: *const Self,
        t: *const [i8; M],
    ) -> FormattedString<tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>>>
    {
        FormattedString::<tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>>>::with_parts(tuple_cat_tuple_tuple_3::<*const TupleI8Array<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>>, TupleI8ArrayI8<FormattedStringPartI8<[i8; M]>>, FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>, *const FormattedStringPartI8<[i8; N]>, *const FormattedStringPart<Ts1>, __integer_sequence_2, *const TupleI8Array<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>>, (), (), (), ()>(&raw const (*this).parts, &mut make_tuple_13::<FormattedStringPartI8<[i8; M]>, TupleI8ArrayI8<FormattedStringPartI8<[i8; M]>>, FormattedStringPartI8<[i8; M]>>(FormattedStringPartI8::<[i8; M]> { value: t as *const i8, _of: std::marker::PhantomData })))
    }
}

impl<const N: usize> FormattedString<TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shl<T: Copy>(
        this: *const Self,
        t: T,
    ) -> FormattedString<TupleI8Array<FormattedStringPartI8<[i8; N]>, FormattedStringPart<T>>> {
        FormattedString::<TupleI8Array<FormattedStringPartI8<[i8; N]>, FormattedStringPart<T>>>::with_parts(
            tuple_cat_tuple_tuple::<
                *const TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
                TupleFormattedStringPart<FormattedStringPart<T>>,
                TupleI8Array<FormattedStringPartI8<[i8; N]>, FormattedStringPart<T>>,
                tuple_2_3<*const FormattedStringPartI8<[i8; N]>, *mut FormattedStringPart<T>>,
                (),
                tuple_1<*const FormattedStringPartI8<[i8; N]>>,
                *const FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<T>,
                *const FormattedStringPartI8<[i8; N]>,
                FormattedStringPartI8<[i8; N]>,
            >(
                &raw const (*this).parts,
                &mut make_tuple_13::<
                    FormattedStringPart<T>,
                    TupleFormattedStringPart<FormattedStringPart<T>>,
                    FormattedStringPart<T>,
                >(FormattedStringPart::<T> { value: t }),
            ),
        )
    }
}

impl<T: Copy> FormattedString<T> {
    #[inline]
    pub unsafe fn with_parts(parts: T) -> Self { Self { parts } }
}

#[cfg(feature = "v8")]
rt::forward!(FormattedString<TupleI8ArrayI8Usize_2> as Format: value() -> &'static rt::Const<string_view> = &FORMATTED_STRING_FORMAT_USIZE_I8);
#[cfg(feature = "v8")]
rt::forward!(FormattedString<TupleI8ArrayI8Usize_3> as Format: value() -> &'static rt::Const<string_view> = &FORMATTED_STRING_FORMAT_USIZE_I8_2);
#[cfg(feature = "v8")]
rt::forward!(FormattedString<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2> as Format_2: value() -> &'static rt::Const<string_view> = &FORMATTED_STRING_FORMAT_USIZE_I8_4);
#[cfg(feature = "v8")]
rt::forward!(FormattedString<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3> as Format_2: value() -> &'static rt::Const<string_view> = &FORMATTED_STRING_FORMAT_USIZE_I8_5);
#[cfg(feature = "v8")]
rt::forward!(FormattedString<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4> as Format_2: value() -> &'static rt::Const<string_view> = &FORMATTED_STRING_FORMAT_USIZE_I8_6);
#[cfg(feature = "v8")]
rt::forward!(FormattedString<TupleI8ArrayI8Usize_8> as Format: value() -> &'static rt::Const<string_view> = &FORMATTED_STRING_FORMAT_USIZE_I8_3);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEscaped {
    pub str_: string,
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).str_); }

    #[inline]
    pub unsafe fn new<T: Copy>(value: *const Handle<T>) -> Self
    where
        *mut ostream: PrintArrayType<Handle<T>, T>,
    {
        let mut this = Self { str_: string::new() };
        rt::object!(s = ostringstream::construct());
        <*mut ostream as PrintArrayType<Handle<T>, T>>::print_array_type(s as *mut ostream, *value);
        {
            rt::temp!(t, string);
            ostringstream::str(t.p(), s);
            string::assign_move(&raw mut this.str_, t.live());
        }
        this
    }

    #[inline]
    pub unsafe fn from_string(str_: *mut string) -> Self { Self { str_: string::new_move(str_) } }

    #[inline]
    pub unsafe fn from_ostringstream(os: *const ostringstream) -> Self {
        let mut this = Self { str_: rt::room!(string) };
        ostringstream::str(&raw mut this.str_, os);
        this
    }
}

#[inline]
pub unsafe fn print_json_escaped(os: *mut ostream, e: *const JSONEscaped) -> *mut ostream {
    for c in rt::values(string::begin(&raw const (*e).str_).__i, string::end(&raw const (*e).str_).__i) {
        JSONEscaped::pipe_character(os, c);
    }
    os
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn pipe_character(os: *mut ostream, c: i8) -> *mut ostream {
        if c as u8 == b'"' {
            return print_str(os, c"\\\"".as_ptr());
        }
        if c == 92 {
            return print_str(os, c"\\\\".as_ptr());
        }
        if c == 8 {
            return print_str(os, c"\\b".as_ptr());
        }
        if c == 12 {
            return print_str(os, c"\\f".as_ptr());
        }
        if c as u8 == b'\n' {
            return print_str(os, c"\\n".as_ptr());
        }
        if c == 13 {
            return print_str(os, c"\\r".as_ptr());
        }
        if c == 9 {
            return print_str(os, c"\\t".as_ptr());
        }
        print_i8(os, c)
    }
}

impl rt::Destroy for JSONEscaped {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSONEscaped) { JSONEscaped::destroy(this) }
}

pub trait PrintArrayType<T, T_2>: Sized {
    unsafe fn print_array_type(os: *mut ostream, t: T) -> *mut ostream;
}
