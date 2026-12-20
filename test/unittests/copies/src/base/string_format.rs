// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{
    FormattedString, FormattedStringPart_u32, FormattedStringPart_usize, impl__FormattedStringPart_i8_array_5c014,
};
use crate::src::copies::lib::array::{array_i8_21, array_i8_35, array_i8_8};
use crate::src::copies::lib::tuple::{
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_75d2a,
    make_tuple_FormattedStringPart_u32, make_tuple_FormattedStringPart_usize, tuple_FormattedStringPart_u32,
    tuple_FormattedStringPart_usize,
};
use crate::test_::unittests::copies::lib::array::{array_i8_1, array_i8_12, array_i8_3, array_i8_4, array_i8_47};
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_87c1f,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_ad675,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_b5cf4,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_c8b7f,
    __Cr_tuple_FormattedStringPart_i8_array_1a5f7, __Cr_tuple_FormattedStringPart_i8_array_fd92e, apply_fn_ref_1945,
    apply_fn_ref_3092, apply_fn_ref_a323, apply_fn_ref_a7f8, apply_fn_ref_eab1, apply_fn_ref_tuple_ref,
    make_tuple_FormattedStringPart_i32, tuple_8597, tuple_88b8, tuple_FormattedStringPart_i32, tuple_c986,
    tuple_cat_3bca, tuple_cat_65bb, tuple_cat_75b5, tuple_cat_ab79, tuple_cat_d6ff, tuple_cat_fe19,
    tuple_cat_tuple_ref_6a7f, tuple_cat_tuple_ref_83ac, tuple_cat_tuple_ref_8c6d, tuple_cat_tuple_ref_df2f,
    tuple_cat_tuple_ref_e6df, tuple_cd5f, tuple_f44c, tuple_f77e,
};

// Store in an array with static linkage, so we can reference it from the
// {std::string_view} below.
pub static JoinedStringViews_array: rt::Const<array_i8_1> = rt::Const::new(rt::zeroed());

pub static JoinedStringViews_kFormatPart_73e0_array: rt::Const<array_i8_12> =
    rt::Const::new(array_i8_12 { __elems_: rt::chars(b"%s%d%s%lu%s") });

pub static impl__JoinedStringViews_kFormatPart_array_dcab9: rt::Const<array_i8_3> =
    rt::Const::new(array_i8_3 { __elems_: rt::chars(b"%s") });

pub static impl__JoinedStringViews_kFormatPart_array_4ec0a: rt::Const<array_i8_3> =
    rt::Const::new(array_i8_3 { __elems_: rt::chars(b"%d") });

pub static JoinedStringViews_kFormatPart_a137_array: rt::Const<array_i8_8> =
    rt::Const::new(array_i8_8 { __elems_: rt::chars(b"%u%s%lu") });

pub static impl__JoinedStringViews_kFormatPart_array_a5524: rt::Const<array_i8_4> =
    rt::Const::new(array_i8_4 { __elems_: rt::chars(b"%lu") });

// Use a single implementation for all integral types; this avoids hassle with
// int32_t, int64_t, long, long long sometimes being the same types and
// sometimes not, depending on the platform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringPart_i32 {
    pub value: i32,
}

impl FormattedStringPart_i32 {
    pub const kIs64Bit: bool = size_of::<i32>() == 8;
}

impl FormattedStringPart_u32 {
    pub const kIs64Bit: bool = size_of::<u32>() == 8;
}

impl FormattedStringPart_usize {
    pub const kIs64Bit: bool = size_of::<usize>() == 8;
}

impl FormattedStringPart_i32 {
    pub const kIsSigned: bool = true;
}

impl FormattedStringPart_u32 {
    pub const kIsSigned: bool = false;
}

impl FormattedStringPart_usize {
    pub const kIsSigned: bool = false;
}

impl FormattedStringPart_i32 {
    pub const kMaxLen: i32 = if Self::kIs64Bit { 20 } else { 10 } + if Self::kIsSigned { 1 } else { 0 };
}

impl FormattedStringPart_u32 {
    pub const kMaxLen: i32 = if Self::kIs64Bit { 20 } else { 10 } + if Self::kIsSigned { 1 } else { 0 };
}

impl FormattedStringPart_usize {
    pub const kMaxLen: i32 = if Self::kIs64Bit { 20 } else { 10 } + if Self::kIsSigned { 1 } else { 0 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_d264c {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_960f8 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_5b722 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_83dbc {
    pub value: *const i8,
}

impl impl__FormattedStringPart_i8_array_d264c {
    pub const kCharArraySize: usize = 10;
}

impl impl__FormattedStringPart_i8_array_5c014 {
    pub const kCharArraySize: usize = 2;
}

impl impl__FormattedStringPart_i8_array_5b722 {
    pub const kCharArraySize: usize = 5;
}

impl impl__FormattedStringPart_i8_array_83dbc {
    pub const kCharArraySize: usize = 6;
}

impl impl__FormattedStringPart_i8_array_d264c {
    pub const kMaxLen: i32 = (Self::kCharArraySize - 1) as i32;
}

impl impl__FormattedStringPart_i8_array_5c014 {
    pub const kMaxLen: i32 = (Self::kCharArraySize - 1) as i32;
}

impl impl__FormattedStringPart_i8_array_5b722 {
    pub const kMaxLen: i32 = (Self::kCharArraySize - 1) as i32;
}

impl impl__FormattedStringPart_i8_array_83dbc {
    pub const kMaxLen: i32 = (Self::kCharArraySize - 1) as i32;
}

pub unsafe fn PrintFormattedStringToArray_kFormat_1() -> array_i8_1 {
    let mut message = rt::room!(array_i8_1);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    *array_i8_1::op_index(&raw mut message, 0) = 0;
    message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_47_0b95_plain(
    p0: usize,
    p1: u32,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array_i8_47 {
    PrintFormattedStringToArray_kFormat_47_0b95(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_47_0b95(
    parts: impl__FormattedStringPart_i8_array_d264c,
    parts_2: FormattedStringPart_i32,
    parts_3: impl__FormattedStringPart_i8_array_83dbc,
    parts_4: FormattedStringPart_usize,
    parts_5: impl__FormattedStringPart_i8_array_5c014,
) -> array_i8_47 {
    rt::large!(message, array_i8_47);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_47::data(message),
        47,
        (*FormattedString_i8_array_i32_84de_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    rt::check!(characters >= 0 && characters < 47, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_4_2fde_plain(p0: usize) -> array_i8_4 {
    PrintFormattedStringToArray_kFormat_4_2fde(rt::same_bytes(p0))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_4_2fde(
    parts: impl__FormattedStringPart_i8_array_960f8,
) -> array_i8_4 {
    let mut message = rt::room!(array_i8_4);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_4::data(&raw mut message),
        4,
        (*FormattedString_i8_array_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value),
    );
    rt::check!(characters >= 0 && characters < 4, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_12_fad0_plain(p0: u32) -> array_i8_12 {
    PrintFormattedStringToArray_kFormat_12_fad0(rt::same_bytes(p0))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_12_fad0(parts: FormattedStringPart_i32) -> array_i8_12 {
    rt::large!(message, array_i8_12);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_12::data(message),
        12,
        (*FormattedString_i32_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value),
    );
    rt::check!(characters >= 0 && characters < 12, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_35_18ed_plain(p0: u32, p1: usize, p2: usize) -> array_i8_35 {
    PrintFormattedStringToArray_kFormat_35_18ed(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_35_18ed(
    parts: FormattedStringPart_u32,
    parts_2: impl__FormattedStringPart_i8_array_5b722,
    parts_3: FormattedStringPart_usize,
) -> array_i8_35 {
    rt::large!(message, array_i8_35);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_35::data(message),
        35,
        (*FormattedString_u32_i8_array_usize_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 35, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_21_4459_plain(p0: usize) -> array_i8_21 {
    PrintFormattedStringToArray_kFormat_21_4459(rt::same_bytes(p0))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_21_4459(parts: FormattedStringPart_usize) -> array_i8_21 {
    rt::large!(message, array_i8_21);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_21::data(message),
        21,
        (*FormattedString_usize_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value),
    );
    rt::check!(characters >= 0 && characters < 21, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

// `FormattedString` allows to format strings with statically known number and
// type of constituents.
// The class stores all values that should be printed, and generates the final
// string via `SNPrintF` into a `std::array`, without any dynamic memory
// allocation. The format string is computed statically.
// This makes this class not only very performant, but also suitable for
// situations where we do not want to perform any memory allocation (like for
// reporting OOM or fatal errors).
//
// Use like this:
//   auto message = FormattedString{} << "Cannot allocate " << size << " bytes";
//   V8::FatalProcessOutOfMemory(nullptr, message.PrintToArray().data());
//
// This code is compiled into the equivalent of
//   std::array<char, 34> message_arr;
//   int chars = SNPrintF(message_arr.data(), 34, "%s%d%s", "Cannot allocate ",
//                        size, " bytes");
//   CHECK(chars >= 0 && chars < 34);
//   V8::FatalProcessOutOfMemory(nullptr, message_arr.data());
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_i32_84de {
    pub parts_: tuple_8597,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_i32_i8_array_usize {
    pub parts_: tuple_f77e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_i32_i8_array {
    pub parts_: tuple_cd5f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_i32 {
    pub parts_: tuple_c986,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_8be71 {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_fd92e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_93eb6 {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_1a5f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i32 {
    pub parts_: tuple_FormattedStringPart_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_u32_i8_array_usize {
    pub parts_: tuple_88b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_u32_i8_array {
    pub parts_: tuple_f44c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_u32 {
    pub parts_: tuple_FormattedStringPart_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_usize {
    pub parts_: tuple_FormattedStringPart_usize,
}

impl FormattedString {
    pub const kMaxLen: i32 = 1;
}

pub static FormattedString_kMaxLen_: rt::Const<i32> = rt::Const::new(FormattedString::kMaxLen);

impl FormattedString_i8_array_i32_84de {
    pub const kMaxLen: i32 = 1
        + impl__FormattedStringPart_i8_array_d264c::kMaxLen
        + FormattedStringPart_i32::kMaxLen
        + impl__FormattedStringPart_i8_array_83dbc::kMaxLen
        + FormattedStringPart_usize::kMaxLen
        + impl__FormattedStringPart_i8_array_5c014::kMaxLen;
}

impl FormattedString_i32 {
    pub const kMaxLen: i32 = 1 + FormattedStringPart_i32::kMaxLen;
}

pub static FormattedString_i32_kMaxLen_: rt::Const<i32> = rt::Const::new(FormattedString_i32::kMaxLen);

impl FormattedString_u32_i8_array_usize {
    pub const kMaxLen: i32 = 1
        + FormattedStringPart_u32::kMaxLen
        + impl__FormattedStringPart_i8_array_5b722::kMaxLen
        + FormattedStringPart_usize::kMaxLen;
}

impl FormattedString_usize {
    pub const kMaxLen: i32 = 1 + FormattedStringPart_usize::kMaxLen;
}

pub static FormattedString_usize_kMaxLen_: rt::Const<i32> = rt::Const::new(FormattedString_usize::kMaxLen);

pub static FormattedString_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_array.p() as *const i8, __size_: 0 });

pub static FormattedString_i8_array_i32_84de_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_73e0_array.p() as *const i8, __size_: 11 });

pub static FormattedString_i8_array_kFormat: rt::Const<string_view> = rt::Const::new(string_view {
    __data_: impl__JoinedStringViews_kFormatPart_array_dcab9.p() as *const i8,
    __size_: 2,
});

pub static FormattedString_i32_kFormat: rt::Const<string_view> = rt::Const::new(string_view {
    __data_: impl__JoinedStringViews_kFormatPart_array_4ec0a.p() as *const i8,
    __size_: 2,
});

pub static FormattedString_u32_i8_array_usize_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_a137_array.p() as *const i8, __size_: 7 });

pub static FormattedString_usize_kFormat: rt::Const<string_view> = rt::Const::new(string_view {
    __data_: impl__JoinedStringViews_kFormatPart_array_a5524.p() as *const i8,
    __size_: 3,
});

impl FormattedString {
    // Add one more part to the FormattedString. Only allowed on r-value ref (i.e.
    // temporary object) to avoid misuse like `FormattedString<> str; str << 3;`
    // instead of `auto str = FormattedString{} << 3;`.
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_85e96(
        this: *const Self,
        t: *const [i8; 10],
    ) -> base_FormattedString_i8_array_8be71 {
        base_FormattedString_i8_array_8be71::new(tuple_cat_tuple_ref_8c6d(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_b5cf4(
                impl__FormattedStringPart_i8_array_d264c { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_f213b(
        this: *const Self,
        t: *const [i8; 4],
    ) -> base_FormattedString_i8_array_93eb6 {
        base_FormattedString_i8_array_93eb6::new(tuple_cat_tuple_ref_e6df(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_87c1f(
                impl__FormattedStringPart_i8_array_960f8 { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn op_shl_i32(this: *const Self, t: i32) -> FormattedString_i32 {
        FormattedString_i32::new(tuple_cat_tuple_ref_df2f(
            (*this).parts_,
            &mut make_tuple_FormattedStringPart_i32(FormattedStringPart_i32 { value: t }),
        ))
    }

    #[inline]
    pub unsafe fn op_shl_u32(this: *const Self, t: u32) -> FormattedString_u32 {
        FormattedString_u32::new(tuple_cat_tuple_ref_83ac(
            (*this).parts_,
            &mut make_tuple_FormattedStringPart_u32(FormattedStringPart_u32 { value: t }),
        ))
    }

    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> FormattedString_usize {
        FormattedString_usize::new(tuple_cat_tuple_ref_6a7f(
            (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl FormattedString_i8_array_i32_i8_array_usize {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(this: *const Self, t: *const [i8; 2]) -> FormattedString_i8_array_i32_84de {
        FormattedString_i8_array_i32_84de::new(tuple_cat_3bca(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_75d2a(
                impl__FormattedStringPart_i8_array_5c014 { value: t as *const i8 },
            ),
        ))
    }
}

impl FormattedString_i8_array_i32_i8_array {
    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> FormattedString_i8_array_i32_i8_array_usize {
        FormattedString_i8_array_i32_i8_array_usize::new(tuple_cat_65bb(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl FormattedString_i8_array_i32 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(this: *const Self, t: *const [i8; 6]) -> FormattedString_i8_array_i32_i8_array {
        FormattedString_i8_array_i32_i8_array::new(tuple_cat_75b5(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_ad675(
                impl__FormattedStringPart_i8_array_83dbc { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_8be71 {
    #[inline]
    pub unsafe fn op_shl_i32(this: *const Self, t: i32) -> FormattedString_i8_array_i32 {
        FormattedString_i8_array_i32::new(tuple_cat_d6ff(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_i32(FormattedStringPart_i32 { value: t }),
        ))
    }
}

impl FormattedString_u32_i8_array {
    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> FormattedString_u32_i8_array_usize {
        FormattedString_u32_i8_array_usize::new(tuple_cat_fe19(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl FormattedString_u32 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(this: *const Self, t: *const [i8; 5]) -> FormattedString_u32_i8_array {
        FormattedString_u32_i8_array::new(tuple_cat_ab79(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_c8b7f(
                impl__FormattedStringPart_i8_array_5b722 { value: t as *const i8 },
            ),
        ))
    }
}

impl FormattedString {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_1 {
        apply_fn_ref_tuple_ref(Some(PrintFormattedStringToArray_kFormat_1), (*this).parts_)
    }
}

impl FormattedString_i8_array_i32_84de {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_47 {
        apply_fn_ref_eab1(Some(PrintFormattedStringToArray_kFormat_47_0b95_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_93eb6 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_4 {
        apply_fn_ref_1945(Some(PrintFormattedStringToArray_kFormat_4_2fde_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i32 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_12 {
        apply_fn_ref_a7f8(Some(PrintFormattedStringToArray_kFormat_12_fad0_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_u32_i8_array_usize {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_35 {
        apply_fn_ref_a323(Some(PrintFormattedStringToArray_kFormat_35_18ed_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_usize {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_21 {
        apply_fn_ref_3092(Some(PrintFormattedStringToArray_kFormat_21_4459_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_i32_84de {
    #[inline]
    pub unsafe fn new(parts: tuple_8597) -> Self { Self { parts_: parts } }
}

impl FormattedString_i8_array_i32_i8_array_usize {
    #[inline]
    pub unsafe fn new(parts: tuple_f77e) -> Self { Self { parts_: parts } }
}

impl FormattedString_i8_array_i32_i8_array {
    #[inline]
    pub unsafe fn new(parts: tuple_cd5f) -> Self { Self { parts_: parts } }
}

impl FormattedString_i8_array_i32 {
    #[inline]
    pub unsafe fn new(parts: tuple_c986) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_8be71 {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_fd92e) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_93eb6 {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_1a5f7) -> Self { Self { parts_: parts } }
}

impl FormattedString_i32 {
    #[inline]
    pub unsafe fn new(parts: tuple_FormattedStringPart_i32) -> Self { Self { parts_: parts } }
}

impl FormattedString_u32_i8_array_usize {
    #[inline]
    pub unsafe fn new(parts: tuple_88b8) -> Self { Self { parts_: parts } }
}

impl FormattedString_u32_i8_array {
    #[inline]
    pub unsafe fn new(parts: tuple_f44c) -> Self { Self { parts_: parts } }
}

impl FormattedString_u32 {
    #[inline]
    pub unsafe fn new(parts: tuple_FormattedStringPart_u32) -> Self { Self { parts_: parts } }
}

impl FormattedString_usize {
    #[inline]
    pub unsafe fn new(parts: tuple_FormattedStringPart_usize) -> Self { Self { parts_: parts } }
}
