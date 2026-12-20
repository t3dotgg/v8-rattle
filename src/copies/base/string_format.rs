// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::lib::array::array;
use crate::lib::ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI8ArrayI8Usize_2, TupleI8ArrayI8Usize_3, TupleI8ArrayI8Usize_8, TupleI8ArrayU32FormattedStringPart,
    TupleI8ArrayU32_2, TupleI8ArrayUsizeFormattedStringPartI8Array_2,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4, TupleI8ArrayUsize_21, apply, apply_4, apply_5,
    apply_fn_i8, tuple_0,
};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{
    FormattedString, FormattedStringPart, FormattedStringPartI8, JSONEscaped, print_formatted_string_to_array,
    print_formatted_string_to_array_usize,
};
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
        array::<i8, 53>::data_mut(message),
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
        array::<i8, 34>::data_mut(message),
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
        array::<i8, 78>::data_mut(message),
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
        array::<i8, 38>::data_mut(message),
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

pub static FORMATTED_STRING_FORMAT_U32_2: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART.p() as *const i8,
    __size: 9,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE_I8: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART.p() as *const i8,
    __size: 7,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE_I8_2: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_2.p() as *const i8,
    __size: 7,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY.p() as *const i8,
    __size: 5,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE_2: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_2.p() as *const i8,
    __size: 10,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE_I8_4: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART.p() as *const i8,
    __size: 12,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_U32: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_2.p() as *const i8,
    __size: 4,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE_I8_5: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART.p() as *const i8,
    __size: 12,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE_I8_6: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_FORMAT_PART_FORMAT_PART.p() as *const i8,
    __size: 12,
    _of: std::marker::PhantomData,
});

pub static FORMATTED_STRING_FORMAT_USIZE_I8_3: rt::Const<string_view> = rt::Const::new(string_view {
    __data: JOINED_STRING_VIEWS_ARRAY_FORMAT_PART_3.p() as *const i8,
    __size: 7,
    _of: std::marker::PhantomData,
});

impl FormattedString<tuple_0> {
    #[inline]
    pub unsafe fn new() -> Self { Self { parts: rt::room!(tuple_0) } }
}

impl FormattedString<TupleI8ArrayU32FormattedStringPart> {
    /// Print this FormattedString into an array. Does not allocate any dynamic
    /// memory. The result lives on the stack of the caller.
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 53> {
        apply_4::<
            Option<unsafe fn(usize, usize, usize, u32) -> array<i8, 53>>,
            *const TupleI8ArrayU32FormattedStringPart,
            array<i8, 53>,
            Option<unsafe fn(usize, usize, usize, u32) -> array<i8, 53>>,
            *const TupleI8ArrayU32FormattedStringPart,
            FormattedStringPartI8<[i8; 13]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 11]>,
            FormattedStringPart<u32>,
            (),
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_53), &raw const (*this).parts)
    }
}

impl FormattedString<TupleI8ArrayI8Usize_2> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 56> {
        apply_5::<
            Option<unsafe fn(usize, usize, usize) -> array<i8, 56>>,
            *const TupleI8ArrayI8Usize_2,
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

impl FormattedString<TupleI8ArrayI8Usize_3> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 58> {
        apply_5::<
            Option<unsafe fn(usize, usize, usize) -> array<i8, 58>>,
            *const TupleI8ArrayI8Usize_3,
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

impl FormattedString<TupleI8ArrayUsize_21> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 34> {
        apply::<
            Option<unsafe fn(usize, usize) -> array<i8, 34>>,
            *const TupleI8ArrayUsize_21,
            array<i8, 34>,
            Option<unsafe fn(usize, usize) -> array<i8, 34>>,
            *const TupleI8ArrayUsize_21,
            (),
            (),
            (),
            0,
            0,
            0,
            0,
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_34), &raw const (*this).parts)
    }
}

impl FormattedString<TupleI8ArrayUsizeFormattedStringPartI8Array_2> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 78> {
        apply_4::<
            Option<unsafe fn(usize, usize, usize, usize) -> array<i8, 78>>,
            *const TupleI8ArrayUsizeFormattedStringPartI8Array_2,
            array<i8, 78>,
            Option<unsafe fn(usize, usize, usize, usize) -> array<i8, 78>>,
            *const TupleI8ArrayUsizeFormattedStringPartI8Array_2,
            FormattedStringPartI8<[i8; 18]>,
            FormattedStringPart<usize>,
            FormattedStringPartI8<[i8; 21]>,
            FormattedStringPart<usize>,
            (),
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_78), &raw const (*this).parts)
    }
}

impl FormattedString<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_2> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 110> {
        apply_fn_i8::<usize, 110, 26, usize, 44>(
            Some(print_formatted_string_to_array_plain_110),
            &raw const (*this).parts,
        )
    }
}

impl FormattedString<TupleI8ArrayU32_2> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 38> {
        apply::<
            Option<unsafe fn(usize, u32) -> array<i8, 38>>,
            *const TupleI8ArrayU32_2,
            array<i8, 38>,
            Option<unsafe fn(usize, u32) -> array<i8, 38>>,
            *const TupleI8ArrayU32_2,
            (),
            (),
            (),
            0,
            0,
            0,
            0,
            0,
            0,
        >(Some(print_formatted_string_to_array_plain_38), &raw const (*this).parts)
    }
}

impl FormattedString<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_3> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 108> {
        apply_fn_i8::<usize, 108, 31, usize, 37>(
            Some(print_formatted_string_to_array_plain_108),
            &raw const (*this).parts,
        )
    }
}

impl FormattedString<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart_4> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 93> {
        apply_fn_i8::<usize, 93, 34, usize, 19>(
            Some(print_formatted_string_to_array_plain_93),
            &raw const (*this).parts,
        )
    }
}

impl FormattedString<TupleI8ArrayI8Usize_8> {
    #[inline(always)]
    pub unsafe fn print_to_array(this: *const Self) -> array<i8, 73> {
        apply_5::<
            Option<unsafe fn(usize, usize, usize) -> array<i8, 73>>,
            *const TupleI8ArrayI8Usize_8,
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

impl JSONEscaped {
    #[inline]
    pub unsafe fn from_object(value: *const TaggedObject) -> Self {
        let mut this = Self { str_: string::new() };
        rt::object!(s = ostringstream::construct());
        print_object(s as *mut ostream, *value);
        {
            rt::temp!(t, string);
            ostringstream::str(t.p(), s);
            string::assign_move(&raw mut this.str_, t.live());
        }
        this
    }
}
