// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use std::marker::PhantomData;
use crate::lib::array::array;
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleFormattedStringPart, TupleI8ArrayI8, TupleI8ArrayI8Usize_2, TupleI8ArrayI8Usize_3, TupleI8ArrayI8Usize_8,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4, make_tuple_with_arg, tuple, tuple_0, tuple_5,
    tuple_cat,
};
use crate::lib::utility::__integer_sequence;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::OS;
#[cfg(feature = "v8")]
use crate::src::copies::base::string_format::{
    FORMATTED_STRING_FORMAT_USIZE_I8, FORMATTED_STRING_FORMAT_USIZE_I8_2, FORMATTED_STRING_FORMAT_USIZE_I8_3,
    FORMATTED_STRING_FORMAT_USIZE_I8_4, FORMATTED_STRING_FORMAT_USIZE_I8_5, FORMATTED_STRING_FORMAT_USIZE_I8_6,
};
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
use rt::{Place as _, Ptr, Text as _};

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
    pub value: Ptr<i8>,
    pub _of: PhantomData<T>,
}

pub unsafe fn print_formatted_string_to_array<const MAX_LEN: i32, const N: usize, const M: usize, const K: usize>(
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
    let characters = OS::snprintf(
        message.data_mut(),
        K,
        <FormattedString<
            tuple<FormattedStringPartI8<[i8; N]>, FormattedStringPart<usize>, FormattedStringPartI8<[i8; M]>>,
        > as Format>::value()
        .p()
        .data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    check!(characters >= 0 && characters < MAX_LEN, c"characters >= 0 && characters < kMaxLen");
    // DCHECK_EQ('\0', message[characters]);
    *message
}

pub unsafe fn print_formatted_string_to_array_usize<
    const MAX_LEN: i32,
    const N: usize,
    const M: usize,
    const K: usize,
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
    let characters = OS::snprintf(
        message.data_mut(),
        K,
        <FormattedString<
            tuple_5<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<usize>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<usize>,
                FormattedStringPartI8<[i8; 2]>,
            >,
        > as Format_2>::value()
        .p()
        .data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    check!(characters >= 0 && characters < MAX_LEN, c"characters >= 0 && characters < kMaxLen");
    // DCHECK_EQ('\0', message[characters]);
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
/// string via `snprintf` into a `std::array`, without any dynamic memory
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
///   int chars = snprintf(message_arr.data(), 34, "%s%d%s", "Cannot allocate ",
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
    #[inline]
    pub unsafe fn shl_i8_2<const N: usize>(
        &self,
        t: Ptr<[i8; N]>,
    ) -> FormattedString<TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>> {
        FormattedString::with_parts(tuple_cat::<
            Ptr<tuple_0>,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            _,
            Ptr<TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>>,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            _,
            __integer_sequence,
            _,
        >(
            self.parts,
            Ptr::to(&mut make_tuple_with_arg::<
                FormattedStringPartI8<[i8; N]>,
                _,
                TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            >(FormattedStringPartI8::<[i8; N]> { value: t.cast(), _of: PhantomData })),
        ))
    }

    #[inline]
    pub unsafe fn shl_move<T: Copy>(&self, t: T) -> FormattedString<TupleFormattedStringPart<FormattedStringPart<T>>> {
        FormattedString::with_parts(tuple_cat::<
            Ptr<tuple_0>,
            TupleFormattedStringPart<FormattedStringPart<T>>,
            _,
            Ptr<TupleFormattedStringPart<FormattedStringPart<T>>>,
            TupleFormattedStringPart<FormattedStringPart<T>>,
            _,
            __integer_sequence,
            _,
        >(
            self.parts,
            Ptr::to(&mut make_tuple_with_arg::<
                FormattedStringPart<T>,
                _,
                TupleFormattedStringPart<FormattedStringPart<T>>,
            >(FormattedStringPart::<T> { value: t })),
        ))
    }
}

impl<T: Copy> FormattedString<T> {
    #[inline]
    pub unsafe fn shl_i8<const N: usize, U: Copy, V: Copy>(&self, t: Ptr<[i8; N]>) -> FormattedString<U>
    where
        Ptr<T>: TupleCat<
                TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
                U,
                Ptr<T>,
                TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
                V,
                (),
            >,
    {
        FormattedString::with_parts(<Ptr<T> as TupleCat<
            TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            U,
            Ptr<T>,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            V,
            (),
        >>::tuple_cat(
            self.parts.p(),
            Ptr::to(&mut make_tuple_with_arg::<
                FormattedStringPartI8<[i8; N]>,
                _,
                TupleI8ArrayI8<FormattedStringPartI8<[i8; N]>>,
            >(FormattedStringPartI8::<[i8; N]> { value: t.cast(), _of: PhantomData })),
        ))
    }

    #[inline]
    pub unsafe fn shl<U: Copy, V: Copy, W: Copy>(&self, t: U) -> FormattedString<V>
    where
        Ptr<T>: TupleCat<
                TupleFormattedStringPart<FormattedStringPart<U>>,
                V,
                Ptr<T>,
                TupleFormattedStringPart<FormattedStringPart<U>>,
                W,
                (),
            >,
    {
        FormattedString::with_parts(<Ptr<T> as TupleCat<
            TupleFormattedStringPart<FormattedStringPart<U>>,
            V,
            Ptr<T>,
            TupleFormattedStringPart<FormattedStringPart<U>>,
            W,
            (),
        >>::tuple_cat(
            self.parts.p(),
            Ptr::to(&mut make_tuple_with_arg::<
                FormattedStringPart<U>,
                _,
                TupleFormattedStringPart<FormattedStringPart<U>>,
            >(FormattedStringPart::<U> { value: t })),
        ))
    }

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

pub trait TupleCat<T, U, _Tuple0, _Tuples0, V, W>: Sized {
    unsafe fn tuple_cat(__t0: Self, __tpls: Ptr<T>) -> U;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEscaped {
    pub str_: string,
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn destroy(&self) { self.str_.destroy(); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new<T: Copy>(value: Ptr<Handle_2<T>>) -> Self
    where
        Ptr<ostream>: OpShl<Handle_2<T>, T>,
    {
        let this = Self { str_: string::new() };
        rt::object!(s = ostringstream::construct());
        <Ptr<ostream> as OpShl<Handle_2<T>, T>>::op_shl(s.cast(), *value);
        {
            rt::object!(string, t = s.str());
            this.str_.assign_move(t);
        }
        this
    }

    #[inline]
    pub unsafe fn from_string(str_: Ptr<string>) -> Self { Self { str_: string::new_move(str_) } }

    #[inline]
    pub unsafe fn from_ostringstream(os: Ptr<ostringstream>) -> Self {
        let mut this = Self { str_: rt::room!(string) };
        os.str(this.str_.p());
        this
    }
}

#[inline]
pub unsafe fn print_json_escaped(os: Ptr<ostream>, e: Ptr<JSONEscaped>) -> Ptr<ostream> {
    for c in rt::values(e.str_.begin().__i, e.str_.end().__i) {
        JSONEscaped::pipe_character(os, c);
    }
    os
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn pipe_character(os: Ptr<ostream>, c: i8) -> Ptr<ostream> {
        if c as u8 == b'"' {
            return print_str(os, c"\\\"".p());
        }
        if c == 92 {
            return print_str(os, c"\\\\".p());
        }
        if c == 8 {
            return print_str(os, c"\\b".p());
        }
        if c == 12 {
            return print_str(os, c"\\f".p());
        }
        if c as u8 == b'\n' {
            return print_str(os, c"\\n".p());
        }
        if c == 13 {
            return print_str(os, c"\\r".p());
        }
        if c == 9 {
            return print_str(os, c"\\t".p());
        }
        print_i8(os, c)
    }
}

impl rt::Destroy for JSONEscaped {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSONEscaped) { JSONEscaped::destroy(&*this) }
}

pub trait OpShl<T, T_2>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, handle: T) -> Ptr<ostream>;
}
