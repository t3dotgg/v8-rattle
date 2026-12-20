// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::array::{
    __Cr_array_i8_6_a11ed, array_i8_10, array_i8_108, array_i8_11, array_i8_110, array_i8_13, array_i8_34, array_i8_38,
    array_i8_5, array_i8_53, array_i8_56, array_i8_58, array_i8_73, array_i8_78, array_i8_8, array_i8_93,
};
use crate::src::copies::lib::tuple::{
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_327bf,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_40c74,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_59639,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_5f3bc,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_60cf7,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_71f0e,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_75d2a,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_899dc,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_9b5aa,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_9c77d,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_ad5dd,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_b4416,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_c92b4,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_d01f9,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_d9b72,
    __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_f4231,
    __Cr_tuple_FormattedStringPart_i8_array_0d275, __Cr_tuple_FormattedStringPart_i8_array_38341,
    __Cr_tuple_FormattedStringPart_i8_array_883a4, __Cr_tuple_FormattedStringPart_i8_array_8c7d5,
    __Cr_tuple_FormattedStringPart_i8_array_c56c2, __Cr_tuple_FormattedStringPart_i8_array_ebae5,
    __Cr_tuple_FormattedStringPart_i8_array_f23b9, __Cr_tuple_FormattedStringPart_i8_array_f2bd0, apply_fn_ref_0a92,
    apply_fn_ref_0b88, apply_fn_ref_2368, apply_fn_ref_3ad2, apply_fn_ref_3ced, apply_fn_ref_8de4, apply_fn_ref_948c,
    apply_fn_ref_b73f, apply_fn_ref_c94a, apply_fn_ref_f7d9, make_tuple_FormattedStringPart_u32,
    make_tuple_FormattedStringPart_usize, tuple_1613, tuple_1c36, tuple_2a6d, tuple_3078, tuple_4904, tuple_6cbf,
    tuple_71b9, tuple_72a0, tuple_7602, tuple_78e1, tuple_82fd, tuple_8de1, tuple_aae1, tuple_b1d4, tuple_b84b,
    tuple_bf19, tuple_c2e3, tuple_cat_0048, tuple_cat_00ca, tuple_cat_1784, tuple_cat_22d8, tuple_cat_23e1,
    tuple_cat_47fe, tuple_cat_4d0d, tuple_cat_5990, tuple_cat_5bf9, tuple_cat_6468, tuple_cat_74d9, tuple_cat_8f99,
    tuple_cat_9684, tuple_cat_b791, tuple_cat_b84f, tuple_cat_b854, tuple_cat_b8a4, tuple_cat_c41c, tuple_cat_c666,
    tuple_cat_cd52, tuple_cat_d33c, tuple_cat_d9b8, tuple_cat_dfcc, tuple_cat_eed1, tuple_cat_tuple_ref_1a6c,
    tuple_cat_tuple_ref_645b, tuple_cat_tuple_ref_a5cf, tuple_cat_tuple_ref_be95, tuple_cat_tuple_ref_c565,
    tuple_cat_tuple_ref_c6a5, tuple_cat_tuple_ref_cc14, tuple_cat_tuple_ref_d378, tuple_ccb5, tuple_cd41, tuple_e2e8,
    tuple_e81c, tuple_eaf6, tuple_f0b9, tuple_f290,
};
use crate::src::handles::handles::{Handle_HeapObject, Handle_Map, op_shl_HeapObject, op_shl_Map};
use crate::src::objects::objects::op_shl_Tagged_Object;
use crate::src::objects::tagged::Tagged_Object;

// Store in an array with static linkage, so we can reference it from the
// {std::string_view} below.
pub static JoinedStringViews_kFormatPart_559c_array: rt::Const<array_i8_10> =
    rt::Const::new(array_i8_10 { __elems_: rt::chars(b"%s%lu%s%u") });

pub static JoinedStringViews_kFormatPart_c9d5_array: rt::Const<array_i8_8> =
    rt::Const::new(array_i8_8 { __elems_: rt::chars(b"%s%lu%s") });

pub static JoinedStringViews_kFormatPart_13b6_array: rt::Const<array_i8_8> =
    rt::Const::new(array_i8_8 { __elems_: rt::chars(b"%s%lu%s") });

pub static impl__JoinedStringViews_kFormatPart_kFormatPart_array_e038e: rt::Const<__Cr_array_i8_6_a11ed> =
    rt::Const::new(__Cr_array_i8_6_a11ed { __elems_: rt::chars(b"%s%lu") });

pub static JoinedStringViews_kFormatPart_751f_array: rt::Const<array_i8_11> =
    rt::Const::new(array_i8_11 { __elems_: rt::chars(b"%s%lu%s%lu") });

pub static JoinedStringViews_kFormatPart_ef24_array: rt::Const<array_i8_13> =
    rt::Const::new(array_i8_13 { __elems_: rt::chars(b"%s%lu%s%lu%s") });

pub static impl__JoinedStringViews_kFormatPart_kFormatPart_array_f3faf: rt::Const<array_i8_5> =
    rt::Const::new(array_i8_5 { __elems_: rt::chars(b"%s%u") });

pub static JoinedStringViews_kFormatPart_bc04_array: rt::Const<array_i8_13> =
    rt::Const::new(array_i8_13 { __elems_: rt::chars(b"%s%lu%s%lu%s") });

pub static JoinedStringViews_kFormatPart_2659_array: rt::Const<array_i8_13> =
    rt::Const::new(array_i8_13 { __elems_: rt::chars(b"%s%lu%s%lu%s") });

pub static JoinedStringViews_kFormatPart_7668_array: rt::Const<array_i8_8> =
    rt::Const::new(array_i8_8 { __elems_: rt::chars(b"%s%lu%s") });

// Use a single implementation for all integral types; this avoids hassle with
// int32_t, int64_t, long, long long sometimes being the same types and
// sometimes not, depending on the platform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringPart_u32 {
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringPart_usize {
    pub value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_515a8 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_ec7eb {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_a4f1a {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_2ff66 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_60473 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_22504 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_19ae7 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_c6431 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_adb19 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_5c014 {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_3188d {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_d024e {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_4494f {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_8ae2f {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_e1fce {
    pub value: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_i8_array_d0ffb {
    pub value: *const i8,
}

pub unsafe fn PrintFormattedStringToArray_kFormat_53_a5ce_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: u32,
) -> array_i8_53 {
    PrintFormattedStringToArray_kFormat_53_a5ce(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_53_a5ce(
    parts: impl__FormattedStringPart_i8_array_ec7eb,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_515a8,
    parts_4: FormattedStringPart_u32,
) -> array_i8_53 {
    rt::large!(message, array_i8_53);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_53::data(message),
        53,
        (*FormattedString_i8_array_usize_i8_array_u32_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value),
    );
    rt::check!(characters >= 0 && characters < 53, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_56_e55f_plain(p0: usize, p1: usize, p2: usize) -> array_i8_56 {
    PrintFormattedStringToArray_kFormat_56_e55f(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_56_e55f(
    parts: impl__FormattedStringPart_i8_array_ec7eb,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_19ae7,
) -> array_i8_56 {
    rt::large!(message, array_i8_56);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_56::data(message),
        56,
        (*base_FormattedString_i8_array_usize_i8_array_kFormat_5e01f.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 56, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_58_3289_plain(p0: usize, p1: usize, p2: usize) -> array_i8_58 {
    PrintFormattedStringToArray_kFormat_58_3289(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_58_3289(
    parts: impl__FormattedStringPart_i8_array_ec7eb,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_c6431,
) -> array_i8_58 {
    rt::large!(message, array_i8_58);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_58::data(message),
        58,
        (*base_FormattedString_i8_array_usize_i8_array_kFormat_7b037.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 58, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_34_f1e4_plain(p0: usize, p1: usize) -> array_i8_34 {
    PrintFormattedStringToArray_kFormat_34_f1e4(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_34_f1e4(
    parts: impl__FormattedStringPart_i8_array_a4f1a,
    parts_2: FormattedStringPart_usize,
) -> array_i8_34 {
    rt::large!(message, array_i8_34);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_34::data(message),
        34,
        (*FormattedString_i8_array_usize_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value),
    );
    rt::check!(characters >= 0 && characters < 34, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_78_801c_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> array_i8_78 {
    PrintFormattedStringToArray_kFormat_78_801c(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_78_801c(
    parts: impl__FormattedStringPart_i8_array_2ff66,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_22504,
    parts_4: FormattedStringPart_usize,
) -> array_i8_78 {
    rt::large!(message, array_i8_78);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_78::data(message),
        78,
        (*FormattedString_i8_array_usize_i8_array_usize_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value),
    );
    rt::check!(characters >= 0 && characters < 78, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_110_c17d_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array_i8_110 {
    PrintFormattedStringToArray_kFormat_110_c17d(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_110_c17d(
    parts: impl__FormattedStringPart_i8_array_c6431,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_8ae2f,
    parts_4: FormattedStringPart_usize,
    parts_5: impl__FormattedStringPart_i8_array_5c014,
) -> array_i8_110 {
    rt::large!(message, array_i8_110);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_110::data(message),
        110,
        (*FormattedString_i8_array_usize_866e_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    rt::check!(characters >= 0 && characters < 110, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_38_b37f_plain(p0: usize, p1: u32) -> array_i8_38 {
    PrintFormattedStringToArray_kFormat_38_b37f(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_38_b37f(
    parts: impl__FormattedStringPart_i8_array_adb19,
    parts_2: FormattedStringPart_u32,
) -> array_i8_38 {
    rt::large!(message, array_i8_38);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_38::data(message),
        38,
        (*FormattedString_i8_array_u32_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value),
    );
    rt::check!(characters >= 0 && characters < 38, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_108_e224_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array_i8_108 {
    PrintFormattedStringToArray_kFormat_108_e224(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_108_e224(
    parts: impl__FormattedStringPart_i8_array_3188d,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_4494f,
    parts_4: FormattedStringPart_usize,
    parts_5: impl__FormattedStringPart_i8_array_5c014,
) -> array_i8_108 {
    rt::large!(message, array_i8_108);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_108::data(message),
        108,
        (*FormattedString_i8_array_usize_399e_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    rt::check!(characters >= 0 && characters < 108, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_93_39e3_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> array_i8_93 {
    PrintFormattedStringToArray_kFormat_93_39e3(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_93_39e3(
    parts: impl__FormattedStringPart_i8_array_d024e,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_60473,
    parts_4: FormattedStringPart_usize,
    parts_5: impl__FormattedStringPart_i8_array_5c014,
) -> array_i8_93 {
    rt::large!(message, array_i8_93);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_93::data(message),
        93,
        (*FormattedString_i8_array_usize_1dd6_kFormat.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    rt::check!(characters >= 0 && characters < 93, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_73_ae33_plain(p0: usize, p1: usize, p2: usize) -> array_i8_73 {
    PrintFormattedStringToArray_kFormat_73_ae33(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_73_ae33(
    parts: impl__FormattedStringPart_i8_array_e1fce,
    parts_2: FormattedStringPart_usize,
    parts_3: impl__FormattedStringPart_i8_array_d0ffb,
) -> array_i8_73 {
    rt::large!(message, array_i8_73);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        array_i8_73::data(message),
        73,
        (*base_FormattedString_i8_array_usize_i8_array_kFormat_85f21.p()).__Cr_data_const_6cc5d(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 73, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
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
pub struct FormattedString {
    pub parts_: tuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_usize_i8_array_u32 {
    pub parts_: tuple_1613,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_24c8d {
    pub parts_: tuple_b1d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_ed8e1 {
    pub parts_: tuple_cd41,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_47afb {
    pub parts_: tuple_82fd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_8d4bb {
    pub parts_: tuple_71b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_7268a {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_c56c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_08842 {
    pub parts_: tuple_2a6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_b9625 {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_883a4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_usize_7d710 {
    pub parts_: tuple_72a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_d0b39 {
    pub parts_: tuple_4904,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_31eb7 {
    pub parts_: tuple_c2e3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_4aff1 {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_38341,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_usize_866e {
    pub parts_: tuple_6cbf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_usize_61fd2 {
    pub parts_: tuple_b84b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_a9a0a {
    pub parts_: tuple_bf19,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_3b078 {
    pub parts_: tuple_ccb5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_2cbb2 {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_f2bd0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_u32 {
    pub parts_: tuple_7602,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_2d03c {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_8c7d5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_usize_399e {
    pub parts_: tuple_f290,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_usize_94e51 {
    pub parts_: tuple_aae1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_80684 {
    pub parts_: tuple_3078,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_52725 {
    pub parts_: tuple_e2e8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_8a67d {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_0d275,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedString_i8_array_usize_1dd6 {
    pub parts_: tuple_78e1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_usize_d6244 {
    pub parts_: tuple_e81c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_e2976 {
    pub parts_: tuple_1c36,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_b117b {
    pub parts_: tuple_f0b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_67e40 {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_f23b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_i8_array_ee7e3 {
    pub parts_: tuple_8de1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_usize_b795f {
    pub parts_: tuple_eaf6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_i8_array_924cd {
    pub parts_: __Cr_tuple_FormattedStringPart_i8_array_ebae5,
}

pub static FormattedString_i8_array_usize_i8_array_u32_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_559c_array.p() as *const i8, __size_: 9 });

pub static base_FormattedString_i8_array_usize_i8_array_kFormat_5e01f: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_c9d5_array.p() as *const i8, __size_: 7 });

pub static base_FormattedString_i8_array_usize_i8_array_kFormat_7b037: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_13b6_array.p() as *const i8, __size_: 7 });

pub static FormattedString_i8_array_usize_kFormat: rt::Const<string_view> = rt::Const::new(string_view {
    __data_: impl__JoinedStringViews_kFormatPart_kFormatPart_array_e038e.p() as *const i8,
    __size_: 5,
});

pub static FormattedString_i8_array_usize_i8_array_usize_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_751f_array.p() as *const i8, __size_: 10 });

pub static FormattedString_i8_array_usize_866e_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_ef24_array.p() as *const i8, __size_: 12 });

pub static FormattedString_i8_array_u32_kFormat: rt::Const<string_view> = rt::Const::new(string_view {
    __data_: impl__JoinedStringViews_kFormatPart_kFormatPart_array_f3faf.p() as *const i8,
    __size_: 4,
});

pub static FormattedString_i8_array_usize_399e_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_bc04_array.p() as *const i8, __size_: 12 });

pub static FormattedString_i8_array_usize_1dd6_kFormat: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_2659_array.p() as *const i8, __size_: 12 });

pub static base_FormattedString_i8_array_usize_i8_array_kFormat_85f21: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: JoinedStringViews_kFormatPart_7668_array.p() as *const i8, __size_: 7 });

impl FormattedString {
    #[inline]
    pub unsafe fn new() -> Self { Self { parts_: rt::room!(tuple) } }

    // Add one more part to the FormattedString. Only allowed on r-value ref (i.e.
    // temporary object) to avoid misuse like `FormattedString<> str; str << 3;`
    // instead of `auto str = FormattedString{} << 3;`.
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_4ba60(
        this: *const Self,
        t: *const [i8; 13],
    ) -> base_FormattedString_i8_array_7268a {
        base_FormattedString_i8_array_7268a::new(tuple_cat_tuple_ref_c565(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_f4231(
                impl__FormattedStringPart_i8_array_ec7eb { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_1c22d(
        this: *const Self,
        t: *const [i8; 14],
    ) -> base_FormattedString_i8_array_b9625 {
        base_FormattedString_i8_array_b9625::new(tuple_cat_tuple_ref_645b(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_9c77d(
                impl__FormattedStringPart_i8_array_a4f1a { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_20aea(
        this: *const Self,
        t: *const [i8; 18],
    ) -> base_FormattedString_i8_array_4aff1 {
        base_FormattedString_i8_array_4aff1::new(tuple_cat_tuple_ref_1a6c(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_d9b72(
                impl__FormattedStringPart_i8_array_2ff66 { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_c9050(
        this: *const Self,
        t: *const [i8; 26],
    ) -> base_FormattedString_i8_array_2cbb2 {
        base_FormattedString_i8_array_2cbb2::new(tuple_cat_tuple_ref_a5cf(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_9b5aa(
                impl__FormattedStringPart_i8_array_c6431 { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_a011e(
        this: *const Self,
        t: *const [i8; 28],
    ) -> base_FormattedString_i8_array_2d03c {
        base_FormattedString_i8_array_2d03c::new(tuple_cat_tuple_ref_d378(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_ad5dd(
                impl__FormattedStringPart_i8_array_adb19 { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_30a20(
        this: *const Self,
        t: *const [i8; 31],
    ) -> base_FormattedString_i8_array_8a67d {
        base_FormattedString_i8_array_8a67d::new(tuple_cat_tuple_ref_cc14(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_71f0e(
                impl__FormattedStringPart_i8_array_3188d { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_e194a(
        this: *const Self,
        t: *const [i8; 34],
    ) -> base_FormattedString_i8_array_67e40 {
        base_FormattedString_i8_array_67e40::new(tuple_cat_tuple_ref_c6a5(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_d01f9(
                impl__FormattedStringPart_i8_array_d024e { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_96d2e(
        this: *const Self,
        t: *const [i8; 47],
    ) -> base_FormattedString_i8_array_924cd {
        base_FormattedString_i8_array_924cd::new(tuple_cat_tuple_ref_be95(
            (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_899dc(
                impl__FormattedStringPart_i8_array_e1fce { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_24c8d {
    #[inline]
    pub unsafe fn op_shl_u32_ref(this: *const Self, t: u32) -> FormattedString_i8_array_usize_i8_array_u32 {
        FormattedString_i8_array_usize_i8_array_u32::new(tuple_cat_b854(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_u32(FormattedStringPart_u32 { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_8d4bb {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_ce90a(
        this: *const Self,
        t: *const [i8; 11],
    ) -> base_FormattedString_i8_array_usize_i8_array_24c8d {
        base_FormattedString_i8_array_usize_i8_array_24c8d::new(tuple_cat_d9b8(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_59639(
                impl__FormattedStringPart_i8_array_515a8 { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_807c2(
        this: *const Self,
        t: *const [i8; 24],
    ) -> base_FormattedString_i8_array_usize_i8_array_ed8e1 {
        base_FormattedString_i8_array_usize_i8_array_ed8e1::new(tuple_cat_4d0d(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_60cf7(
                impl__FormattedStringPart_i8_array_19ae7 { value: t as *const i8 },
            ),
        ))
    }

    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_bfc89(
        this: *const Self,
        t: *const [i8; 26],
    ) -> base_FormattedString_i8_array_usize_i8_array_47afb {
        base_FormattedString_i8_array_usize_i8_array_47afb::new(tuple_cat_23e1(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_9b5aa(
                impl__FormattedStringPart_i8_array_c6431 { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_7268a {
    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> base_FormattedString_i8_array_usize_8d4bb {
        base_FormattedString_i8_array_usize_8d4bb::new(tuple_cat_1784(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_b9625 {
    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> base_FormattedString_i8_array_usize_08842 {
        base_FormattedString_i8_array_usize_08842::new(tuple_cat_cd52(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_d0b39 {
    #[inline]
    pub unsafe fn op_shl_usize_ref(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_7d710 {
        base_FormattedString_i8_array_usize_i8_array_usize_7d710::new(tuple_cat_47fe(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_31eb7 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(
        this: *const Self,
        t: *const [i8; 21],
    ) -> base_FormattedString_i8_array_usize_i8_array_d0b39 {
        base_FormattedString_i8_array_usize_i8_array_d0b39::new(tuple_cat_9684(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_c92b4(
                impl__FormattedStringPart_i8_array_22504 { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_4aff1 {
    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> base_FormattedString_i8_array_usize_31eb7 {
        base_FormattedString_i8_array_usize_31eb7::new(tuple_cat_22d8(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_61fd2 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(this: *const Self, t: *const [i8; 2]) -> FormattedString_i8_array_usize_866e {
        FormattedString_i8_array_usize_866e::new(tuple_cat_6468(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_75d2a(
                impl__FormattedStringPart_i8_array_5c014 { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_a9a0a {
    #[inline]
    pub unsafe fn op_shl_usize_ref(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_61fd2 {
        base_FormattedString_i8_array_usize_i8_array_usize_61fd2::new(tuple_cat_c41c(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_3b078 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(
        this: *const Self,
        t: *const [i8; 44],
    ) -> base_FormattedString_i8_array_usize_i8_array_a9a0a {
        base_FormattedString_i8_array_usize_i8_array_a9a0a::new(tuple_cat_eed1(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_327bf(
                impl__FormattedStringPart_i8_array_8ae2f { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_2cbb2 {
    #[inline]
    pub unsafe fn op_shl_usize_ref(this: *const Self, t: usize) -> base_FormattedString_i8_array_usize_3b078 {
        base_FormattedString_i8_array_usize_3b078::new(tuple_cat_5bf9(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_2d03c {
    #[inline]
    pub unsafe fn op_shl_u32(this: *const Self, t: u32) -> FormattedString_i8_array_u32 {
        FormattedString_i8_array_u32::new(tuple_cat_74d9(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_u32(FormattedStringPart_u32 { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_94e51 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(this: *const Self, t: *const [i8; 2]) -> FormattedString_i8_array_usize_399e {
        FormattedString_i8_array_usize_399e::new(tuple_cat_b84f(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_75d2a(
                impl__FormattedStringPart_i8_array_5c014 { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_80684 {
    #[inline]
    pub unsafe fn op_shl_usize_ref(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_94e51 {
        base_FormattedString_i8_array_usize_i8_array_usize_94e51::new(tuple_cat_8f99(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_52725 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(
        this: *const Self,
        t: *const [i8; 37],
    ) -> base_FormattedString_i8_array_usize_i8_array_80684 {
        base_FormattedString_i8_array_usize_i8_array_80684::new(tuple_cat_c666(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_b4416(
                impl__FormattedStringPart_i8_array_4494f { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_8a67d {
    #[inline]
    pub unsafe fn op_shl_usize_ref(this: *const Self, t: usize) -> base_FormattedString_i8_array_usize_52725 {
        base_FormattedString_i8_array_usize_52725::new(tuple_cat_b8a4(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_d6244 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(this: *const Self, t: *const [i8; 2]) -> FormattedString_i8_array_usize_1dd6 {
        FormattedString_i8_array_usize_1dd6::new(tuple_cat_dfcc(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_75d2a(
                impl__FormattedStringPart_i8_array_5c014 { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_e2976 {
    #[inline]
    pub unsafe fn op_shl_usize_ref(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_d6244 {
        base_FormattedString_i8_array_usize_i8_array_usize_d6244::new(tuple_cat_b791(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_b117b {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(
        this: *const Self,
        t: *const [i8; 19],
    ) -> base_FormattedString_i8_array_usize_i8_array_e2976 {
        base_FormattedString_i8_array_usize_i8_array_e2976::new(tuple_cat_00ca(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_40c74(
                impl__FormattedStringPart_i8_array_60473 { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_67e40 {
    #[inline]
    pub unsafe fn op_shl_usize_ref(this: *const Self, t: usize) -> base_FormattedString_i8_array_usize_b117b {
        base_FormattedString_i8_array_usize_b117b::new(tuple_cat_d33c(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_b795f {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(
        this: *const Self,
        t: *const [i8; 7],
    ) -> base_FormattedString_i8_array_usize_i8_array_ee7e3 {
        base_FormattedString_i8_array_usize_i8_array_ee7e3::new(tuple_cat_0048(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_FormattedStringPart_i8_array_FormattedStringPart_i8_array_ref_1148_5f3bc(
                impl__FormattedStringPart_i8_array_d0ffb { value: t as *const i8 },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_924cd {
    #[inline]
    pub unsafe fn op_shl_usize_ref(this: *const Self, t: usize) -> base_FormattedString_i8_array_usize_b795f {
        base_FormattedString_i8_array_usize_b795f::new(tuple_cat_5990(
            &raw const (*this).parts_,
            &mut make_tuple_FormattedStringPart_usize(FormattedStringPart_usize { value: t }),
        ))
    }
}

impl FormattedString_i8_array_usize_i8_array_u32 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_53 {
        apply_fn_ref_0a92(Some(PrintFormattedStringToArray_kFormat_53_a5ce_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_usize_i8_array_ed8e1 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_56 {
        apply_fn_ref_0b88(Some(PrintFormattedStringToArray_kFormat_56_e55f_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_usize_i8_array_47afb {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_58 {
        apply_fn_ref_948c(Some(PrintFormattedStringToArray_kFormat_58_3289_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_usize_08842 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_34 {
        apply_fn_ref_3ced(Some(PrintFormattedStringToArray_kFormat_34_f1e4_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_7d710 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_78 {
        apply_fn_ref_2368(Some(PrintFormattedStringToArray_kFormat_78_801c_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_usize_866e {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_110 {
        apply_fn_ref_3ad2(Some(PrintFormattedStringToArray_kFormat_110_c17d_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_u32 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_38 {
        apply_fn_ref_b73f(Some(PrintFormattedStringToArray_kFormat_38_b37f_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_usize_399e {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_108 {
        apply_fn_ref_f7d9(Some(PrintFormattedStringToArray_kFormat_108_e224_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_usize_1dd6 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_93 {
        apply_fn_ref_8de4(Some(PrintFormattedStringToArray_kFormat_93_39e3_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_usize_i8_array_ee7e3 {
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> array_i8_73 {
        apply_fn_ref_c94a(Some(PrintFormattedStringToArray_kFormat_73_ae33_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_usize_i8_array_u32 {
    #[inline]
    pub unsafe fn new(parts: tuple_1613) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_24c8d {
    #[inline]
    pub unsafe fn new(parts: tuple_b1d4) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_ed8e1 {
    #[inline]
    pub unsafe fn new(parts: tuple_cd41) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_47afb {
    #[inline]
    pub unsafe fn new(parts: tuple_82fd) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_8d4bb {
    #[inline]
    pub unsafe fn new(parts: tuple_71b9) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_7268a {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_c56c2) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_08842 {
    #[inline]
    pub unsafe fn new(parts: tuple_2a6d) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_b9625 {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_883a4) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_7d710 {
    #[inline]
    pub unsafe fn new(parts: tuple_72a0) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_d0b39 {
    #[inline]
    pub unsafe fn new(parts: tuple_4904) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_31eb7 {
    #[inline]
    pub unsafe fn new(parts: tuple_c2e3) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_4aff1 {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_38341) -> Self { Self { parts_: parts } }
}

impl FormattedString_i8_array_usize_866e {
    #[inline]
    pub unsafe fn new(parts: tuple_6cbf) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_61fd2 {
    #[inline]
    pub unsafe fn new(parts: tuple_b84b) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_a9a0a {
    #[inline]
    pub unsafe fn new(parts: tuple_bf19) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_3b078 {
    #[inline]
    pub unsafe fn new(parts: tuple_ccb5) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_2cbb2 {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_f2bd0) -> Self { Self { parts_: parts } }
}

impl FormattedString_i8_array_u32 {
    #[inline]
    pub unsafe fn new(parts: tuple_7602) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_2d03c {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_8c7d5) -> Self { Self { parts_: parts } }
}

impl FormattedString_i8_array_usize_399e {
    #[inline]
    pub unsafe fn new(parts: tuple_f290) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_94e51 {
    #[inline]
    pub unsafe fn new(parts: tuple_aae1) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_80684 {
    #[inline]
    pub unsafe fn new(parts: tuple_3078) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_52725 {
    #[inline]
    pub unsafe fn new(parts: tuple_e2e8) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_8a67d {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_0d275) -> Self { Self { parts_: parts } }
}

impl FormattedString_i8_array_usize_1dd6 {
    #[inline]
    pub unsafe fn new(parts: tuple_78e1) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_d6244 {
    #[inline]
    pub unsafe fn new(parts: tuple_e81c) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_e2976 {
    #[inline]
    pub unsafe fn new(parts: tuple_1c36) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_b117b {
    #[inline]
    pub unsafe fn new(parts: tuple_f0b9) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_67e40 {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_f23b9) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_i8_array_ee7e3 {
    #[inline]
    pub unsafe fn new(parts: tuple_8de1) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_usize_b795f {
    #[inline]
    pub unsafe fn new(parts: tuple_eaf6) -> Self { Self { parts_: parts } }
}

impl base_FormattedString_i8_array_924cd {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_FormattedStringPart_i8_array_ebae5) -> Self { Self { parts_: parts } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEscaped {
    pub str_: string,
}

impl rt::Destroy for JSONEscaped {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSONEscaped) { JSONEscaped::dtor(this) }
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).str_); }

    #[inline]
    pub unsafe fn ctor_Handle_HeapObject(this: *mut Self, value: *const Handle_HeapObject) {
        string::ctor(&raw mut (*this).str_);
        rt::large!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl_HeapObject(s as *mut ostream, *value);
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), s);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).str_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn ctor_Handle_Map(this: *mut Self, value: *const Handle_Map) {
        string::ctor(&raw mut (*this).str_);
        rt::large!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl_Map(s as *mut ostream, *value);
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), s);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).str_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn ctor_Tagged_Object(this: *mut Self, value: *const Tagged_Object) {
        string::ctor(&raw mut (*this).str_);
        rt::large!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl_Tagged_Object(s as *mut ostream, *value);
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), s);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).str_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, str_: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).str_, str_);
    }

    #[inline]
    pub unsafe fn ctor_ostringstream_ref(this: *mut Self, os: *const ostringstream) {
        ostringstream::str__const(&raw mut (*this).str_, os);
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, e: *const JSONEscaped) -> *mut ostream {
    for c in rt::values(string::begin_const(&raw const (*e).str_).__i_, string::end_const(&raw const (*e).str_).__i_) {
        JSONEscaped::PipeCharacter(os, c);
    }
    os
}

impl JSONEscaped {
    #[inline]
    pub unsafe fn PipeCharacter(os: *mut ostream, c: i8) -> *mut ostream {
        if c as u8 == b'"' {
            return op_shl_char_traits_i8_i8_ptr(os, c"\\\"".as_ptr());
        }
        if c == 92 {
            return op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
        }
        if c == 8 {
            return op_shl_char_traits_i8_i8_ptr(os, c"\\b".as_ptr());
        }
        if c == 12 {
            return op_shl_char_traits_i8_i8_ptr(os, c"\\f".as_ptr());
        }
        if c as u8 == b'\n' {
            return op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
        }
        if c == 13 {
            return op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
        }
        if c == 9 {
            return op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
        }
        op_shl_char_traits_i8(os, c)
    }
}
