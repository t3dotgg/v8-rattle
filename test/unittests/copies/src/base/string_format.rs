// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::lib::array::array;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleFormattedStringPart, TupleI8ArrayI8, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart,
    TupleU32FormattedStringPartMove, TupleU32FormattedStringPartUsize, apply_5, apply_fn_formatted_string_part_tuple,
    apply_fn_i8, apply_tuple_3, make_tuple_13, tuple_0, tuple_1, tuple_cat_tuple_tuple, tuple_cat_tuple_tuple_3,
};
use crate::lib::utility::__integer_sequence_2;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{FormattedString, FormattedStringPart, FormattedStringPartI8};
use crate::test_::unittests::copies::lib::tuple::TupleU32FormattedStringPartU32;

/// Store in an array with static linkage, so we can reference it from the
/// {std::string_view} below.
pub static JOINED_STRING_VIEWS_ARRAY: rt::Const<array<i8, 1>> = rt::Const::new(rt::zeroed());

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART: rt::Const<array<i8, 12>> =
    rt::Const::new(array::<i8, 12> { __elems: rt::chars(b"%s%d%s%lu%s") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART: rt::Const<array<i8, 3>> =
    rt::Const::new(array::<i8, 3> { __elems: rt::chars(b"%s") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_2: rt::Const<array<i8, 3>> =
    rt::Const::new(array::<i8, 3> { __elems: rt::chars(b"%d") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART: rt::Const<array<i8, 8>> =
    rt::Const::new(array::<i8, 8> { __elems: rt::chars(b"%u%s%lu") });

pub static JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_3: rt::Const<array<i8, 4>> =
    rt::Const::new(array::<i8, 4> { __elems: rt::chars(b"%lu") });

impl FormattedStringPart<i32> {
    pub const IS64_BIT: bool = size_of::<i32>() == 8;

    pub const IS_SIGNED: bool = true;

    pub const MAX_LEN: i32 = if Self::IS64_BIT { 20 } else { 10 } + if Self::IS_SIGNED { 1 } else { 0 };
}

impl FormattedStringPart<u32> {
    pub const IS64_BIT: bool = size_of::<u32>() == 8;

    pub const MAX_LEN: i32 = if Self::IS64_BIT { 20 } else { 10 } + if IS_SIGNED { 1 } else { 0 };
}

impl FormattedStringPart<usize> {
    pub const IS64_BIT: bool = size_of::<usize>() == 8;

    pub const MAX_LEN: i32 = if Self::IS64_BIT { 20 } else { 10 } + if IS_SIGNED { 1 } else { 0 };
}

pub const IS_SIGNED: bool = false;

impl FormattedStringPartI8<[i8; 10]> {
    pub const CHAR_ARRAY_SIZE: usize = 10;

    pub const MAX_LEN: i32 = (Self::CHAR_ARRAY_SIZE - 1) as i32;
}

impl FormattedStringPartI8<[i8; 2]> {
    pub const CHAR_ARRAY_SIZE: usize = 2;

    pub const MAX_LEN: i32 = (Self::CHAR_ARRAY_SIZE - 1) as i32;
}

impl FormattedStringPartI8<[i8; 5]> {
    pub const CHAR_ARRAY_SIZE: usize = 5;

    pub const MAX_LEN: i32 = (Self::CHAR_ARRAY_SIZE - 1) as i32;
}

impl FormattedStringPartI8<[i8; 6]> {
    pub const CHAR_ARRAY_SIZE: usize = 6;

    pub const MAX_LEN: i32 = (Self::CHAR_ARRAY_SIZE - 1) as i32;
}

pub unsafe fn print_formatted_string_to_array_1() -> array<i8, 1> {
    let mut message = rt::room!(array<i8, 1>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    *array::<i8, 1>::index_mut(&raw mut message, 0) = 0;
    message
}

pub unsafe fn print_formatted_string_to_array_plain_47(
    p0: usize,
    p1: u32,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array<i8, 47> {
    print_formatted_string_to_array_47(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn print_formatted_string_to_array_47(
    parts: FormattedStringPartI8<[i8; 10]>,
    parts_2: FormattedStringPart<i32>,
    parts_3: FormattedStringPartI8<[i8; 6]>,
    parts_4: FormattedStringPart<usize>,
    parts_5: FormattedStringPartI8<[i8; 2]>,
) -> array<i8, 47> {
    rt::local!(message, array<i8, 47>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 47>::data_mut(message),
        47,
        (*FORMATTED_STRING_FORMAT_I8_I32.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    check!(characters >= 0 && characters < 47, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_4(p0: usize) -> array<i8, 4> {
    print_formatted_string_to_array_4(rt::same_bytes(p0))
}

pub unsafe fn print_formatted_string_to_array_4(parts: FormattedStringPartI8<[i8; 4]>) -> array<i8, 4> {
    let mut message = rt::room!(array<i8, 4>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 4>::data_mut(&raw mut message),
        4,
        (*FORMATTED_STRING_FORMAT_I8.p()).data(),
        rt::va!(parts.value),
    );
    check!(characters >= 0 && characters < 4, c"characters >= 0 && characters < kMaxLen");
    message
}

pub unsafe fn print_formatted_string_to_array_plain_12(p0: u32) -> array<i8, 12> {
    print_formatted_string_to_array_12(rt::same_bytes(p0))
}

pub unsafe fn print_formatted_string_to_array_12(parts: FormattedStringPart<i32>) -> array<i8, 12> {
    rt::local!(message, array<i8, 12>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 12>::data_mut(message),
        12,
        (*FORMATTED_STRING_FORMAT_I32.p()).data(),
        rt::va!(parts.value),
    );
    check!(characters >= 0 && characters < 12, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_35(p0: u32, p1: usize, p2: usize) -> array<i8, 35> {
    print_formatted_string_to_array_35(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn print_formatted_string_to_array_35(
    parts: FormattedStringPart<u32>,
    parts_2: FormattedStringPartI8<[i8; 5]>,
    parts_3: FormattedStringPart<usize>,
) -> array<i8, 35> {
    rt::local!(message, array<i8, 35>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 35>::data_mut(message),
        35,
        (*FORMATTED_STRING_FORMAT_U32.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    check!(characters >= 0 && characters < 35, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn print_formatted_string_to_array_plain_21(p0: usize) -> array<i8, 21> {
    print_formatted_string_to_array_21(rt::same_bytes(p0))
}

pub unsafe fn print_formatted_string_to_array_21(parts: FormattedStringPart<usize>) -> array<i8, 21> {
    rt::local!(message, array<i8, 21>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::sn_print_f(
        array::<i8, 21>::data_mut(message),
        21,
        (*FORMATTED_STRING_FORMAT_USIZE.p()).data(),
        rt::va!(parts.value),
    );
    check!(characters >= 0 && characters < 21, c"characters >= 0 && characters < kMaxLen");
    *message
}

impl FormattedString<tuple_0> {
    pub const MAX_LEN: i32 = 1;

    /// Print this FormattedString into an array. Does not allocate any dynamic
    /// memory. The result lives on the stack of the caller.
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 1> {
        apply_tuple_3::<Option<unsafe fn() -> array<i8, 1>>, array<i8, 1>, Option<unsafe fn() -> array<i8, 1>>, 0>(
            Some(print_formatted_string_to_array_1),
            (*this).parts,
        )
    }
}

pub static MAX_LEN_STATIC: rt::Const<i32> = rt::Const::new(FormattedString::<tuple_0>::MAX_LEN);

impl FormattedString<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart> {
    pub const MAX_LEN: i32 = 1
        + FormattedStringPartI8::<[i8; 10]>::MAX_LEN
        + FormattedStringPart::<i32>::MAX_LEN
        + FormattedStringPartI8::<[i8; 6]>::MAX_LEN
        + FormattedStringPart::<usize>::MAX_LEN
        + FormattedStringPartI8::<[i8; 2]>::MAX_LEN;

    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 47> {
        apply_fn_i8::<u32, 47, 10, i32, 6>(Some(print_formatted_string_to_array_plain_47), &raw const (*this).parts)
    }
}

impl FormattedString<TupleFormattedStringPart<FormattedStringPart<i32>>> {
    pub const MAX_LEN: i32 = 1 + FormattedStringPart::<i32>::MAX_LEN;

    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 12> {
        apply_fn_formatted_string_part_tuple::<
            u32,
            12,
            TupleFormattedStringPart<FormattedStringPart<i32>>,
            FormattedStringPart<i32>,
        >(Some(print_formatted_string_to_array_plain_12), &raw const (*this).parts)
    }
}

pub static MAX_LEN_I32_STATIC: rt::Const<i32> =
    rt::Const::new(FormattedString::<TupleFormattedStringPart<FormattedStringPart<i32>>>::MAX_LEN);

impl FormattedString<TupleU32FormattedStringPartUsize> {
    pub const MAX_LEN: i32 = 1
        + FormattedStringPart::<u32>::MAX_LEN
        + FormattedStringPartI8::<[i8; 5]>::MAX_LEN
        + FormattedStringPart::<usize>::MAX_LEN;

    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 35> {
        apply_5::<
            Option<unsafe fn(u32, usize, usize) -> array<i8, 35>>,
            *const TupleU32FormattedStringPartUsize,
            array<i8, 35>,
            Option<unsafe fn(u32, usize, usize) -> array<i8, 35>>,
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
        >(Some(print_formatted_string_to_array_plain_35), &raw const (*this).parts)
    }
}

impl FormattedString<TupleFormattedStringPart<FormattedStringPart<usize>>> {
    pub const MAX_LEN: i32 = 1 + FormattedStringPart::<usize>::MAX_LEN;

    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 21> {
        apply_fn_formatted_string_part_tuple::<
            usize,
            21,
            TupleFormattedStringPart<FormattedStringPart<usize>>,
            FormattedStringPart<usize>,
        >(Some(print_formatted_string_to_array_plain_21), &raw const (*this).parts)
    }
}

pub static MAX_LEN_USIZE_STATIC: rt::Const<i32> =
    rt::Const::new(FormattedString::<TupleFormattedStringPart<FormattedStringPart<usize>>>::MAX_LEN);

pub static FORMATTED_STRING_FORMAT: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY.p() as *const i8,
    __size: 0,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_I8_I32: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART.p() as *const i8,
    __size: 11,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_I8: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART.p() as *const i8,
    __size: 2,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_I32: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_2.p() as *const i8,
    __size: 2,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_U32: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART.p() as *const i8,
    __size: 7,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_3.p() as *const i8,
    __size: 3,
    _of: std::marker::PhantomData,
});

impl FormattedString<TupleU32FormattedStringPartU32> {
    /// Add one more part to the FormattedString. Only allowed on r-value ref (i.e.
    /// temporary object) to avoid misuse like `FormattedString<> str; str << 3;`
    /// instead of `auto str = FormattedString{} << 3;`.
    #[inline]
    pub unsafe fn shl(this: *const Self, t: usize) -> FormattedString<TupleU32FormattedStringPartUsize> {
        FormattedString::<TupleU32FormattedStringPartUsize>::with_parts(tuple_cat_tuple_tuple_3::<
            *const TupleU32FormattedStringPartU32,
            TupleFormattedStringPart<FormattedStringPart<usize>>,
            FormattedStringPart<u32>,
            FormattedStringPartI8<[i8; 5]>,
            FormattedStringPart<usize>,
            *const FormattedStringPart<u32>,
            *const FormattedStringPartI8<[i8; 5]>,
            __integer_sequence_2,
            *const TupleU32FormattedStringPartU32,
            (),
            (),
            (),
            (),
        >(
            &raw const (*this).parts,
            &mut make_tuple_13::<
                FormattedStringPart<usize>,
                TupleFormattedStringPart<FormattedStringPart<usize>>,
                FormattedStringPart<usize>,
            >(FormattedStringPart::<usize> { value: t }),
        ))
    }
}

impl FormattedString<TupleFormattedStringPart<FormattedStringPart<u32>>> {
    #[inline]
    pub unsafe fn shl(this: *const Self, t: *const [i8; 5]) -> FormattedString<TupleU32FormattedStringPartU32> {
        FormattedString::<TupleU32FormattedStringPartU32>::with_parts(tuple_cat_tuple_tuple::<
            *const TupleFormattedStringPart<FormattedStringPart<u32>>,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; 5]>>,
            TupleU32FormattedStringPartU32,
            TupleU32FormattedStringPartMove,
            (),
            tuple_1<*const FormattedStringPart<u32>>,
            *const FormattedStringPart<u32>,
            FormattedStringPartI8<[i8; 5]>,
            *const FormattedStringPart<u32>,
            FormattedStringPart<u32>,
        >(
            &raw const (*this).parts,
            &mut make_tuple_13::<
                FormattedStringPartI8<[i8; 5]>,
                TupleI8ArrayI8<FormattedStringPartI8<[i8; 5]>>,
                FormattedStringPartI8<[i8; 5]>,
            >(FormattedStringPartI8::<[i8; 5]> {
                value: t as *const i8,
                _of: std::marker::PhantomData,
            }),
        ))
    }
}

impl FormattedString<TupleI8ArrayI8<FormattedStringPartI8<[i8; 4]>>> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 4> {
        apply_fn_formatted_string_part_tuple::<
            usize,
            4,
            TupleI8ArrayI8<FormattedStringPartI8<[i8; 4]>>,
            FormattedStringPartI8<[i8; 4]>,
        >(Some(print_formatted_string_to_array_plain_4), &raw const (*this).parts)
    }
}
