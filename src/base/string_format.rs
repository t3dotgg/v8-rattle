// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::lib::array::array;
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleI8ArrayFormattedStringPartI8_11, TupleU32FormattedStringPart,
    TupleUsizeFormattedStringPartI8ArrayFormattedStringPart_13,
    TupleUsizeFormattedStringPartI8ArrayFormattedStringPart_7,
    TupleUsizeFormattedStringPartI8ArrayFormattedStringPart_8, TupleUsizeFormattedStringPartI8_2,
    TupleUsizeFormattedStringPartU32FormattedStringPart, TupleUsizeFormattedStringPartUsizeFormattedStringPart_4,
    apply, apply_5, apply_6, apply_fn_i8, make_tuple_14, tuple, tuple_2, tuple_3, tuple_4, tuple_5, tuple_6, tuple_cat,
    tuple_cat_tuple, tuple_cat_tuple_2, tuple_cat_tuple_tuple, tuple_cat_tuple_tuple_2,
};
use crate::lib::utility::{IntegerSequence0_1, __integer_sequence};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::utility::{IntegerSequence0_1_2, IntegerSequence0_1_2_2};
use crate::src::handles::handles::{Handle, PrintArrayType};
use crate::src::objects::objects::print_object;
use crate::src::objects::tagged::TaggedObject;

/// Store in an array with static linkage, so we can reference it from the
/// {std::string_view} below.
pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART: rt::Const<array<i8, 10>> =
    rt::Const::new(array::<i8, 10> { __elems: rt::chars(b"%s%lu%s%u") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART: rt::Const<array<i8, 8>> =
    rt::Const::new(array::<i8, 8> { __elems: rt::chars(b"%s%lu%s") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_2: rt::Const<array<i8, 8>> =
    rt::Const::new(array::<i8, 8> { __elems: rt::chars(b"%s%lu%s") });

pub static JOINED_STRING_VIEWS_ARRAY: rt::Const<array<i8, 6>> =
    rt::Const::new(array::<i8, 6> { __elems: rt::chars(b"%s%lu") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_2: rt::Const<array<i8, 11>> =
    rt::Const::new(array::<i8, 11> { __elems: rt::chars(b"%s%lu%s%lu") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART: rt::Const<array<i8, 13>> =
    rt::Const::new(array::<i8, 13> { __elems: rt::chars(b"%s%lu%s%lu%s") });

pub static JOINED_STRING_VIEWS_ARRAY_2: rt::Const<array<i8, 5>> =
    rt::Const::new(array::<i8, 5> { __elems: rt::chars(b"%s%u") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_3: rt::Const<array<i8, 8>> =
    rt::Const::new(array::<i8, 8> { __elems: rt::chars(b"%s%lu%s") });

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

pub unsafe fn print_formatted_string_to_array_plain_53(p0: usize, p1: usize, p2: usize, p3: u32) -> array<i8, 53> {
    print_formatted_string_to_array_53(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub unsafe fn print_formatted_string_to_array_53(
    parts: FormattedStringPartI8<[i8; 13]>,
    parts_2: FormattedStringPart<usize>,
    parts_3: FormattedStringPartI8<[i8; 11]>,
    parts_4: FormattedStringPart<u32>,
) -> array<i8, 53> {
    rt::local!(message, array<i8, 53>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 53>::data(message),
        53,
        (*FORMATTED_STRING_FORMAT_U32_2.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value),
    );
    check!(characters >= 0 && characters < 53, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_56(p0: usize, p1: usize, p2: usize) -> array<i8, 56> {
    print_formatted_string_to_array::<13, 24, 56, 56>(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn print_formatted_string_to_array<const N: usize, const M: usize, const K: usize, const MAX_LEN: i32>(
    parts: FormattedStringPartI8<[i8; N]>,
    parts_2: FormattedStringPart<usize>,
    parts_3: FormattedStringPartI8<[i8; M]>,
) -> array<i8, K>
where
    FormattedString<[i8; N], usize, [i8; M]>: KFormat,
{
    rt::local!(message, array<i8, K>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, K>::data(message),
        K,
        (*<FormattedString<[i8; N], usize, [i8; M]> as KFormat>::value().p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    check!(characters >= 0 && characters < MAX_LEN, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_58(p0: usize, p1: usize, p2: usize) -> array<i8, 58> {
    print_formatted_string_to_array::<13, 26, 58, 58>(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn print_formatted_string_to_array_plain_34(p0: usize, p1: usize) -> array<i8, 34> {
    print_formatted_string_to_array_34(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn print_formatted_string_to_array_34(
    parts: FormattedStringPartI8<[i8; 14]>,
    parts_2: FormattedStringPart<usize>,
) -> array<i8, 34> {
    rt::local!(message, array<i8, 34>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 34>::data(message),
        34,
        (*FORMATTED_STRING_FORMAT_USIZE.p()).data(),
        rt::va!(parts.value, parts_2.value),
    );
    check!(characters >= 0 && characters < 34, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_78(p0: usize, p1: usize, p2: usize, p3: usize) -> array<i8, 78> {
    print_formatted_string_to_array_78(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub unsafe fn print_formatted_string_to_array_78(
    parts: FormattedStringPartI8<[i8; 18]>,
    parts_2: FormattedStringPart<usize>,
    parts_3: FormattedStringPartI8<[i8; 21]>,
    parts_4: FormattedStringPart<usize>,
) -> array<i8, 78> {
    rt::local!(message, array<i8, 78>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 78>::data(message),
        78,
        (*FORMATTED_STRING_FORMAT_USIZE_2.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value),
    );
    check!(characters >= 0 && characters < 78, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_110(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array<i8, 110> {
    print_formatted_string_to_array_usize::<26, 44, 110, 110>(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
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
    FormattedStringI8Usize<[i8; N], usize, [i8; M]>: KFormat_2,
{
    rt::local!(message, array<i8, K>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, K>::data(message),
        K,
        (*<FormattedStringI8Usize<[i8; N], usize, [i8; M]> as KFormat_2>::value().p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    check!(characters >= 0 && characters < MAX_LEN, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_38(p0: usize, p1: u32) -> array<i8, 38> {
    print_formatted_string_to_array_38(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn print_formatted_string_to_array_38(
    parts: FormattedStringPartI8<[i8; 28]>,
    parts_2: FormattedStringPart<u32>,
) -> array<i8, 38> {
    rt::local!(message, array<i8, 38>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 38>::data(message),
        38,
        (*FORMATTED_STRING_FORMAT_U32.p()).data(),
        rt::va!(parts.value, parts_2.value),
    );
    check!(characters >= 0 && characters < 38, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_108(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array<i8, 108> {
    print_formatted_string_to_array_usize::<31, 37, 108, 108>(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn print_formatted_string_to_array_plain_93(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array<i8, 93> {
    print_formatted_string_to_array_usize::<34, 19, 93, 93>(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn print_formatted_string_to_array_plain_73(p0: usize, p1: usize, p2: usize) -> array<i8, 73> {
    print_formatted_string_to_array::<47, 7, 73, 73>(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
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
pub struct FormattedString_4 {
    pub parts: tuple_5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringI8Usize<Ts0, Ts1, Ts2> {
    pub parts: tuple_6<
        FormattedStringPartI8<Ts0>,
        FormattedStringPart<Ts1>,
        FormattedStringPartI8<Ts2>,
        FormattedStringPart<usize>,
        FormattedStringPartI8<[i8; 2]>,
    >,
    pub _of: std::marker::PhantomData<(Ts0, Ts2)>,
}

pub type FormattedStringI8I32I8 = FormattedStringI8Usize<[i8; 10], i32, [i8; 6]>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringI8<Ts0, Ts1, Ts2, Ts3> {
    pub parts: tuple_4<
        FormattedStringPartI8<Ts0>,
        FormattedStringPart<Ts1>,
        FormattedStringPartI8<Ts2>,
        FormattedStringPart<Ts3>,
    >,
    pub _of: std::marker::PhantomData<(Ts0, Ts2)>,
}

pub type FormattedStringI8I32I8_2 = FormattedStringI8<[i8; 10], i32, [i8; 6], usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString<
    Ts0,
    Ts1,
    Ts2,
    T = FormattedStringPartI8<Ts0>,
    U = FormattedStringPart<Ts1>,
    V = FormattedStringPartI8<Ts2>,
> {
    pub parts: tuple_3<T, U, V>,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2)>,
}

pub type FormattedStringI8I32I8_3 = FormattedString<
    [i8; 10],
    i32,
    [i8; 6],
    FormattedStringPartI8<[i8; 10]>,
    FormattedStringPart<i32>,
    FormattedStringPartI8<[i8; 6]>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_2<Ts0, Ts1, T = FormattedStringPartI8<Ts0>, U = FormattedStringPart<Ts1>> {
    pub parts: tuple_2<T, U>,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type FormattedStringI8I32 =
    FormattedString_2<[i8; 10], i32, FormattedStringPartI8<[i8; 10]>, FormattedStringPart<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_3<Ts0, T = FormattedStringPartI8<Ts0>> {
    pub parts: tuple<T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

pub type FormattedStringI8_2 = FormattedString_3<[i8; 10], FormattedStringPartI8<[i8; 10]>>;

pub type FormattedStringI8UsizeU32 = FormattedStringI8<[i8; 13], usize, [i8; 11], u32>;

pub type FormattedStringI8Usize_2 = FormattedString<[i8; 13], usize, [i8; 11]>;

pub type FormattedStringI8Usize_3 = FormattedString<[i8; 13], usize, [i8; 24]>;

pub type FormattedStringI8Usize_4 = FormattedString<[i8; 13], usize, [i8; 26]>;

pub type FormattedStringI8Usize_5 = FormattedString_2<[i8; 13], usize>;

pub type FormattedStringI8Usize_6 = FormattedString_2<[i8; 14], usize>;

pub type FormattedStringI8UsizeUsize = FormattedStringI8<[i8; 18], usize, [i8; 21], usize>;

pub type FormattedStringI8Usize_7 = FormattedString<[i8; 18], usize, [i8; 21]>;

pub type FormattedStringI8Usize_8 = FormattedString_2<[i8; 18], usize>;

pub type FormattedStringI8UsizeUsize_2 = FormattedStringI8Usize<[i8; 26], usize, [i8; 44]>;

pub type FormattedStringI8UsizeUsize_3 = FormattedStringI8<[i8; 26], usize, [i8; 44], usize>;

pub type FormattedStringI8Usize_9 = FormattedString<[i8; 26], usize, [i8; 44]>;

pub type FormattedStringI8Usize_10 = FormattedString_2<[i8; 26], usize>;

pub type FormattedStringI8U32 = FormattedString_2<[i8; 28], u32>;

pub type FormattedStringI8UsizeUsize_4 = FormattedStringI8Usize<[i8; 31], usize, [i8; 37]>;

pub type FormattedStringI8UsizeUsize_5 = FormattedStringI8<[i8; 31], usize, [i8; 37], usize>;

pub type FormattedStringI8Usize_11 = FormattedString<[i8; 31], usize, [i8; 37]>;

pub type FormattedStringI8Usize_12 = FormattedString_2<[i8; 31], usize>;

pub type FormattedStringI8UsizeUsize_6 = FormattedStringI8Usize<[i8; 34], usize, [i8; 19]>;

pub type FormattedStringI8UsizeUsize_7 = FormattedStringI8<[i8; 34], usize, [i8; 19], usize>;

pub type FormattedStringI8Usize_13 = FormattedString<[i8; 34], usize, [i8; 19]>;

pub type FormattedStringI8Usize_14 = FormattedString_2<[i8; 34], usize>;

pub type FormattedStringI8Usize_15 = FormattedString<[i8; 47], usize, [i8; 7]>;

pub type FormattedStringI8Usize_16 = FormattedString_2<[i8; 47], usize>;

pub type FormattedStringI8_3 = FormattedString_3<[i8; 4], FormattedStringPartI8<[i8; 4]>>;

pub type FormattedStringI32 = FormattedString_3<i32, FormattedStringPart<i32>>;

pub type FormattedStringU32I8Usize = FormattedString<
    u32,
    [i8; 5],
    usize,
    FormattedStringPart<u32>,
    FormattedStringPartI8<[i8; 5]>,
    FormattedStringPart<usize>,
>;

pub type FormattedStringU32I8 =
    FormattedString_2<u32, [i8; 5], FormattedStringPart<u32>, FormattedStringPartI8<[i8; 5]>>;

pub type FormattedStringU32 = FormattedString_3<u32, FormattedStringPart<u32>>;

pub type FormattedStringUsize = FormattedString_3<usize, FormattedStringPart<usize>>;

pub static FORMATTED_STRING_FORMAT_U32_2: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART.p() as *const i8,
        __size: 9,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE_I8: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART.p() as *const i8,
        __size: 7,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE_I8_2: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_2.p() as *const i8,
        __size: 7,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY.p() as *const i8,
        __size: 5,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE_2: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_2.p() as *const i8,
        __size: 10,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE_I8_4: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART.p() as *const i8,
        __size: 12,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_U32: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_2.p() as *const i8,
        __size: 4,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE_I8_5: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART.p() as *const i8,
        __size: 12,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE_I8_6: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART.p() as *const i8,
        __size: 12,
        _of: std::marker::PhantomData,
    });

pub static FORMATTED_STRING_FORMAT_USIZE_I8_3: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_3.p() as *const i8,
        __size: 7,
        _of: std::marker::PhantomData,
    });

impl FormattedString_4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { parts: rt::room!(tuple_5) } }

    /// Add one more part to the FormattedString. Only allowed on r-value ref (i.e.
    /// temporary object) to avoid misuse like `FormattedString<> str; str << 3;`
    /// instead of `auto str = FormattedString{} << 3;`.
    #[inline]
    pub unsafe fn shl_i8<const N: usize>(
        this: *const Self,
        t: *const [i8; N],
    ) -> FormattedString_3<[i8; N], FormattedStringPartI8<[i8; N]>> {
        FormattedString_3::<[i8; N], FormattedStringPartI8<[i8; N]>>::new(tuple_cat::<
            tuple_5,
            *mut tuple<FormattedStringPartI8<[i8; N]>>,
            FormattedStringPartI8<[i8; N]>,
            __integer_sequence,
            *const tuple_5,
            tuple<FormattedStringPartI8<[i8; N]>>,
            (),
        >(
            (*this).parts,
            &mut make_tuple_14::<FormattedStringPartI8<[i8; N]>>(FormattedStringPartI8::<[i8; N]> {
                value: t as *const i8,
                _of: std::marker::PhantomData,
            }),
        ))
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(this: *const Self, t: T) -> FormattedString_3<T, FormattedStringPart<T>> {
        FormattedString_3::<T, FormattedStringPart<T>>::new(tuple_cat::<
            tuple_5,
            *mut tuple<FormattedStringPart<T>>,
            FormattedStringPart<T>,
            __integer_sequence,
            *const tuple_5,
            tuple<FormattedStringPart<T>>,
            (),
        >(
            (*this).parts,
            &mut make_tuple_14::<FormattedStringPart<T>>(FormattedStringPart::<T> { value: t }),
        ))
    }
}

impl<const N: usize, Ts1: Copy, const M: usize> FormattedStringI8<[i8; N], Ts1, [i8; M], usize> {
    #[inline]
    pub unsafe fn shl(this: *const Self, t: *const [i8; 2]) -> FormattedStringI8Usize<[i8; N], Ts1, [i8; M]> {
        FormattedStringI8Usize::<[i8; N], Ts1, [i8; M]>::new(tuple_cat_tuple_tuple::<
            *const tuple_4<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<Ts1>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<usize>,
            >,
            TupleI8ArrayFormattedStringPartI8_11,
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 2]>,
            *const FormattedStringPartI8<[i8; N]>,
            *const FormattedStringPart<Ts1>,
            *const FormattedStringPartI8<[i8; M]>,
            *const FormattedStringPart<usize>,
            IntegerSequence0_1_2_2,
            *const tuple_4<
                FormattedStringPartI8<[i8; N]>,
                FormattedStringPart<Ts1>,
                FormattedStringPartI8<[i8; M]>,
                FormattedStringPart<usize>,
            >,
            (),
        >(
            &raw const (*this).parts,
            &mut make_tuple_14::<FormattedStringPartI8<[i8; 2]>>(FormattedStringPartI8::<[i8; 2]> {
                value: t as *const i8,
                _of: std::marker::PhantomData,
            }),
        ))
    }
}

impl<const N: usize, Ts1: Copy, const M: usize>
    FormattedString<
        [i8; N],
        Ts1,
        [i8; M],
        FormattedStringPartI8<[i8; N]>,
        FormattedStringPart<Ts1>,
        FormattedStringPartI8<[i8; M]>,
    >
{
    #[inline]
    pub unsafe fn shl<T: Copy>(this: *const Self, t: T) -> FormattedStringI8<[i8; N], Ts1, [i8; M], T> {
        FormattedStringI8::<[i8; N], Ts1, [i8; M], T>::new(tuple_cat_tuple::<
            *const tuple_3<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>>,
            tuple<FormattedStringPart<T>>,
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<T>,
            *const FormattedStringPartI8<[i8; N]>,
            *const FormattedStringPart<Ts1>,
            *const FormattedStringPartI8<[i8; M]>,
            IntegerSequence0_1_2,
            *const tuple_3<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>, FormattedStringPartI8<[i8; M]>>,
            tuple<FormattedStringPart<T>>,
            (),
        >(
            &raw const (*this).parts,
            &mut make_tuple_14::<FormattedStringPart<T>>(FormattedStringPart::<T> { value: t }),
        ))
    }
}

impl<const N: usize, Ts1: Copy>
    FormattedString_2<[i8; N], Ts1, FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>>
{
    #[inline]
    pub unsafe fn shl<const M: usize>(
        this: *const Self,
        t: *const [i8; M],
    ) -> FormattedString<
        [i8; N],
        Ts1,
        [i8; M],
        FormattedStringPartI8<[i8; N]>,
        FormattedStringPart<Ts1>,
        FormattedStringPartI8<[i8; M]>,
    > {
        FormattedString::<
            [i8; N],
            Ts1,
            [i8; M],
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
        >::new(tuple_cat_tuple_tuple_2::<
            *const tuple_2<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>>,
            tuple<FormattedStringPartI8<[i8; M]>>,
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            *const FormattedStringPartI8<[i8; N]>,
            *const FormattedStringPart<Ts1>,
            IntegerSequence0_1,
            *const tuple_2<FormattedStringPartI8<[i8; N]>, FormattedStringPart<Ts1>>,
            (),
        >(
            &raw const (*this).parts,
            &mut make_tuple_14::<FormattedStringPartI8<[i8; M]>>(FormattedStringPartI8::<[i8; M]> {
                value: t as *const i8,
                _of: std::marker::PhantomData,
            }),
        ))
    }
}

impl<const N: usize> FormattedString_3<[i8; N], FormattedStringPartI8<[i8; N]>> {
    #[inline]
    pub unsafe fn shl<T: Copy>(
        this: *const Self,
        t: T,
    ) -> FormattedString_2<[i8; N], T, FormattedStringPartI8<[i8; N]>, FormattedStringPart<T>> {
        FormattedString_2::<[i8; N], T, FormattedStringPartI8<[i8; N]>, FormattedStringPart<T>>::new(
            tuple_cat_tuple_2::<
                *const tuple<FormattedStringPartI8<[i8; N]>>,
                FormattedStringPart<T>,
                FormattedStringPartI8<[i8; N]>,
                *const FormattedStringPartI8<[i8; N]>,
                *const tuple<FormattedStringPartI8<[i8; N]>>,
                tuple<FormattedStringPart<T>>,
                (),
            >(
                &raw const (*this).parts,
                &mut make_tuple_14::<FormattedStringPart<T>>(FormattedStringPart::<T> { value: t }),
            ),
        )
    }
}

impl FormattedStringI8UsizeU32 {
    /// Print this FormattedString into an array. Does not allocate any dynamic
    /// memory. The result lives on the stack of the caller.
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 53> {
        apply_6::<
            Option<unsafe fn(usize, usize, usize, u32) -> array<i8, 53>>,
            *const TupleUsizeFormattedStringPartU32FormattedStringPart,
            array<i8, 53>,
            Option<unsafe fn(usize, usize, usize, u32) -> array<i8, 53>>,
            *const TupleUsizeFormattedStringPartU32FormattedStringPart,
            FormattedStringPartI8<[i8; 13]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 11]>,
            FormattedStringPart<u32>,
            (),
        >(Some(print_formatted_string_to_array_plain_53), &raw const (*this).parts)
    }
}

impl FormattedStringI8Usize_3 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 56> {
        apply_5::<
            Option<unsafe fn(usize, usize, usize) -> array<i8, 56>>,
            *const TupleUsizeFormattedStringPartI8ArrayFormattedStringPart_7,
            array<i8, 56>,
            Option<unsafe fn(usize, usize, usize) -> array<i8, 56>>,
            (),
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_56), &raw const (*this).parts)
    }
}

impl FormattedStringI8Usize_4 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 58> {
        apply_5::<
            Option<unsafe fn(usize, usize, usize) -> array<i8, 58>>,
            *const TupleUsizeFormattedStringPartI8ArrayFormattedStringPart_8,
            array<i8, 58>,
            Option<unsafe fn(usize, usize, usize) -> array<i8, 58>>,
            (),
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_58), &raw const (*this).parts)
    }
}

impl FormattedStringI8Usize_6 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 34> {
        apply::<
            Option<unsafe fn(usize, usize) -> array<i8, 34>>,
            *const TupleUsizeFormattedStringPartI8_2,
            array<i8, 34>,
            Option<unsafe fn(usize, usize) -> array<i8, 34>>,
            *const TupleUsizeFormattedStringPartI8_2,
            FormattedStringPartI8<[i8; 14]>,
            FormattedStringPart<usize>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_34), &raw const (*this).parts)
    }
}

impl FormattedStringI8UsizeUsize {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 78> {
        apply_6::<
            Option<unsafe fn(usize, usize, usize, usize) -> array<i8, 78>>,
            *const TupleUsizeFormattedStringPartUsizeFormattedStringPart_4,
            array<i8, 78>,
            Option<unsafe fn(usize, usize, usize, usize) -> array<i8, 78>>,
            *const TupleUsizeFormattedStringPartUsizeFormattedStringPart_4,
            FormattedStringPartI8<[i8; 18]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 21]>,
            FormattedStringPart<usize>,
            (),
        >(Some(print_formatted_string_to_array_plain_78), &raw const (*this).parts)
    }
}

impl FormattedStringI8UsizeUsize_2 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 110> {
        apply_fn_i8::<usize, 110, 26, usize, 44>(
            Some(print_formatted_string_to_array_plain_110),
            &raw const (*this).parts,
        )
    }
}

impl FormattedStringI8U32 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 38> {
        apply::<
            Option<unsafe fn(usize, u32) -> array<i8, 38>>,
            *const TupleU32FormattedStringPart,
            array<i8, 38>,
            Option<unsafe fn(usize, u32) -> array<i8, 38>>,
            *const TupleU32FormattedStringPart,
            FormattedStringPartI8<[i8; 28]>,
            FormattedStringPart<u32>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_38), &raw const (*this).parts)
    }
}

impl FormattedStringI8UsizeUsize_4 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 108> {
        apply_fn_i8::<usize, 108, 31, usize, 37>(
            Some(print_formatted_string_to_array_plain_108),
            &raw const (*this).parts,
        )
    }
}

impl FormattedStringI8UsizeUsize_6 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 93> {
        apply_fn_i8::<usize, 93, 34, usize, 19>(
            Some(print_formatted_string_to_array_plain_93),
            &raw const (*this).parts,
        )
    }
}

impl FormattedStringI8Usize_15 {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 73> {
        apply_5::<
            Option<unsafe fn(usize, usize, usize) -> array<i8, 73>>,
            *const TupleUsizeFormattedStringPartI8ArrayFormattedStringPart_13,
            array<i8, 73>,
            Option<unsafe fn(usize, usize, usize) -> array<i8, 73>>,
            (),
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_73), &raw const (*this).parts)
    }
}

impl<const N: usize, Ts1: Copy, const M: usize> FormattedStringI8Usize<[i8; N], Ts1, [i8; M]> {
    #[inline]
    pub unsafe fn new(
        parts: tuple_6<
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 2]>,
        >,
    ) -> Self {
        Self { parts, _of: std::marker::PhantomData }
    }
}

impl<const N: usize, Ts1: Copy, const M: usize, Ts3: Copy> FormattedStringI8<[i8; N], Ts1, [i8; M], Ts3> {
    #[inline]
    pub unsafe fn new(
        parts: tuple_4<
            FormattedStringPartI8<[i8; N]>,
            FormattedStringPart<Ts1>,
            FormattedStringPartI8<[i8; M]>,
            FormattedStringPart<Ts3>,
        >,
    ) -> Self {
        Self { parts, _of: std::marker::PhantomData }
    }
}

impl<Ts0: Copy, Ts1: Copy, Ts2: Copy, T: Copy, U: Copy, V: Copy> FormattedString<Ts0, Ts1, Ts2, T, U, V> {
    #[inline]
    pub unsafe fn new(parts: tuple_3<T, U, V>) -> Self { Self { parts, _of: std::marker::PhantomData } }
}

impl<Ts0: Copy, Ts1: Copy, T: Copy, U: Copy> FormattedString_2<Ts0, Ts1, T, U> {
    #[inline]
    pub unsafe fn new(parts: tuple_2<T, U>) -> Self { Self { parts, _of: std::marker::PhantomData } }
}

impl<Ts0: Copy, T: Copy> FormattedString_3<Ts0, T> {
    #[inline]
    pub unsafe fn new(parts: tuple<T>) -> Self { Self { parts, _of: std::marker::PhantomData } }
}

pub trait KFormat: Sized {
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>>;
}

pub trait KFormat_2: Sized {
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>>;
}

impl KFormat for FormattedStringI8Usize_3 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>> { &FORMATTED_STRING_FORMAT_USIZE_I8 }
}

impl KFormat for FormattedStringI8Usize_4 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>> { &FORMATTED_STRING_FORMAT_USIZE_I8_2 }
}

impl KFormat_2 for FormattedStringI8UsizeUsize_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>> { &FORMATTED_STRING_FORMAT_USIZE_I8_4 }
}

impl KFormat_2 for FormattedStringI8UsizeUsize_4 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>> { &FORMATTED_STRING_FORMAT_USIZE_I8_5 }
}

impl KFormat_2 for FormattedStringI8UsizeUsize_6 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>> { &FORMATTED_STRING_FORMAT_USIZE_I8_6 }
}

impl KFormat for FormattedStringI8Usize_15 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<basic_string_view<i8, CharTraitsI8>> { &FORMATTED_STRING_FORMAT_USIZE_I8_3 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEscaped {
    pub str_: basic_string<i8>,
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).str_); }

    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, value: *const Handle<T>)
    where
        *mut basic_ostream: PrintArrayType<Handle<T>, T>,
    {
        <basic_string<i8>>::construct(&raw mut (*this).str_);
        rt::object!(s = basic_ostringstream::construct());
        <*mut basic_ostream as PrintArrayType<Handle<T>, T>>::print_array_type(s as *mut basic_ostream, *value);
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str(t.p(), s);
            <basic_string<i8>>::assign_move(&raw mut (*this).str_, t.live());
        }
    }

    #[inline]
    pub unsafe fn construct_from_object(this: *mut Self, value: *const TaggedObject) {
        <basic_string<i8>>::construct(&raw mut (*this).str_);
        rt::object!(s = basic_ostringstream::construct());
        print_object(s as *mut basic_ostream, *value);
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str(t.p(), s);
            <basic_string<i8>>::assign_move(&raw mut (*this).str_, t.live());
        }
    }

    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, str_: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_move(&raw mut (*this).str_, str_);
    }

    #[inline]
    pub unsafe fn construct_from_ostringstream(this: *mut Self, os: *const basic_ostringstream) {
        basic_ostringstream::str(&raw mut (*this).str_, os);
    }
}

#[inline]
pub unsafe fn print_json_escaped(os: *mut basic_ostream, e: *const JSONEscaped) -> *mut basic_ostream {
    for c in rt::values(
        <basic_string<i8>>::begin_const(&raw const (*e).str_).__i,
        <basic_string<i8>>::end_const(&raw const (*e).str_).__i,
    ) {
        JSONEscaped::pipe_character(os, c);
    }
    os
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn pipe_character(os: *mut basic_ostream, c: i8) -> *mut basic_ostream {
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
