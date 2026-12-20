// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_apply_fn_ref_T_1370_0cb4b, __Cr_apply_fn_ref_T_1370_afd89, __Cr_make_tuple_T_1148_7d1d1, __Cr_tuple_273e7,
    __Cr_tuple_39ed7, __Cr_tuple_5e5fd, __Cr_tuple_616ed, __Cr_tuple_78ba7, __Cr_tuple_ae173, __tuple_impl_02fc,
    __tuple_impl_0795, __tuple_impl_1729, __tuple_impl_1a0d, __tuple_impl_1d0a, __tuple_impl_1da5, __tuple_impl_2438,
    __tuple_impl_29d1, __tuple_impl_4860, __tuple_impl_5d78, __tuple_impl_72a0, __tuple_impl_7615, __tuple_impl_7755,
    __tuple_impl_83ab, __tuple_impl_8d6a, __tuple_impl_9578, __tuple_impl_a089, __tuple_impl_b6e8, __tuple_impl_dd02,
    __tuple_impl_e63e, __tuple_impl_ec24, __tuple_impl_ff62, tuple_cat,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::tuple::{
    __tuple_impl_749f, __tuple_impl_7958, apply_fn_ref_0a92, apply_fn_ref_2368, apply_fn_ref_3ced, apply_fn_ref_b73f,
    tuple_cat_0048, tuple_cat_00ca, tuple_cat_1784, tuple_cat_22d8, tuple_cat_23e1, tuple_cat_47fe, tuple_cat_4d0d,
    tuple_cat_5990, tuple_cat_5bf9, tuple_cat_6468, tuple_cat_74d9, tuple_cat_8f99, tuple_cat_9684, tuple_cat_b791,
    tuple_cat_b84f, tuple_cat_b854, tuple_cat_b8a4, tuple_cat_c41c, tuple_cat_c666, tuple_cat_cd52, tuple_cat_d33c,
    tuple_cat_d9b8, tuple_cat_dfcc, tuple_cat_eed1,
};
use crate::src::handles::handles::{Handle, op_shl_HeapObject};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::op_shl_Tagged_Object;
use crate::src::objects::tagged::Tagged_Object;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_0f3a, __tuple_impl_29c9, __tuple_impl_5f5d, __tuple_impl_982b, __tuple_impl_a00f, __tuple_impl_e209,
};

/// Store in an array with static linkage, so we can reference it from the
/// {std::string_view} below.
pub static JoinedStringViews_kFormatPart_559c_array: rt::Const<__Cr_array_b7f31<i8, 10>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 10> { __elems_: rt::chars(b"%s%lu%s%u") });

pub static JoinedStringViews_kFormatPart_c9d5_array: rt::Const<__Cr_array_b7f31<i8, 8>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 8> { __elems_: rt::chars(b"%s%lu%s") });

pub static JoinedStringViews_kFormatPart_13b6_array: rt::Const<__Cr_array_b7f31<i8, 8>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 8> { __elems_: rt::chars(b"%s%lu%s") });

pub static impl__JoinedStringViews_kFormatPart_kFormatPart_array_e038e: rt::Const<__Cr_array_b7f31<i8, 6>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 6> { __elems_: rt::chars(b"%s%lu") });

pub static JoinedStringViews_kFormatPart_751f_array: rt::Const<__Cr_array_b7f31<i8, 11>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 11> { __elems_: rt::chars(b"%s%lu%s%lu") });

pub static JoinedStringViews_array: rt::Const<__Cr_array_b7f31<i8, 13>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 13> { __elems_: rt::chars(b"%s%lu%s%lu%s") });

pub static impl__JoinedStringViews_kFormatPart_kFormatPart_array_f3faf: rt::Const<__Cr_array_b7f31<i8, 5>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 5> { __elems_: rt::chars(b"%s%u") });

pub static JoinedStringViews_kFormatPart_7668_array: rt::Const<__Cr_array_b7f31<i8, 8>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 8> { __elems_: rt::chars(b"%s%lu%s") });

/// Use a single implementation for all integral types; this avoids hassle with
/// int32_t, int64_t, long, long long sometimes being the same types and
/// sometimes not, depending on the platform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_e418b<T> {
    pub value: T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__FormattedStringPart_53111<T> {
    pub value: *const i8,
    pub _of: std::marker::PhantomData<T>,
}

pub unsafe fn PrintFormattedStringToArray_kFormat_53_a5ce_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: u32,
) -> __Cr_array_b7f31<i8, 53> {
    PrintFormattedStringToArray_kFormat_53_a5ce(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_53_a5ce(
    parts: impl__FormattedStringPart_53111<[i8; 13]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 11]>,
    parts_4: impl__FormattedStringPart_e418b<u32>,
) -> __Cr_array_b7f31<i8, 53> {
    rt::local!(message, __Cr_array_b7f31<i8, 53>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 53>::data(message),
        53,
        (*FormattedString_i8_array_usize_i8_array_u32_kFormat.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value),
    );
    rt::check!(characters >= 0 && characters < 53, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_56_e55f_plain(
    p0: usize,
    p1: usize,
    p2: usize,
) -> __Cr_array_b7f31<i8, 56> {
    PrintFormattedStringToArray_kFormat_56_e55f(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_56_e55f(
    parts: impl__FormattedStringPart_53111<[i8; 13]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 24]>,
) -> __Cr_array_b7f31<i8, 56> {
    rt::local!(message, __Cr_array_b7f31<i8, 56>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 56>::data(message),
        56,
        (*base_FormattedString_i8_array_usize_i8_array_kFormat_5e01f.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 56, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_58_3289_plain(
    p0: usize,
    p1: usize,
    p2: usize,
) -> __Cr_array_b7f31<i8, 58> {
    PrintFormattedStringToArray_kFormat_58_3289(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_58_3289(
    parts: impl__FormattedStringPart_53111<[i8; 13]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 26]>,
) -> __Cr_array_b7f31<i8, 58> {
    rt::local!(message, __Cr_array_b7f31<i8, 58>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 58>::data(message),
        58,
        (*base_FormattedString_i8_array_usize_i8_array_kFormat_7b037.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 58, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_34_f1e4_plain(p0: usize, p1: usize) -> __Cr_array_b7f31<i8, 34> {
    PrintFormattedStringToArray_kFormat_34_f1e4(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_34_f1e4(
    parts: impl__FormattedStringPart_53111<[i8; 14]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
) -> __Cr_array_b7f31<i8, 34> {
    rt::local!(message, __Cr_array_b7f31<i8, 34>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 34>::data(message),
        34,
        (*FormattedString_i8_array_usize_kFormat.p()).data(),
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
) -> __Cr_array_b7f31<i8, 78> {
    PrintFormattedStringToArray_kFormat_78_801c(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_78_801c(
    parts: impl__FormattedStringPart_53111<[i8; 18]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 21]>,
    parts_4: impl__FormattedStringPart_e418b<usize>,
) -> __Cr_array_b7f31<i8, 78> {
    rt::local!(message, __Cr_array_b7f31<i8, 78>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 78>::data(message),
        78,
        (*FormattedString_i8_array_usize_i8_array_usize_kFormat.p()).data(),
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
) -> __Cr_array_b7f31<i8, 110> {
    PrintFormattedStringToArray_kFormat_110_c17d(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_110_c17d(
    parts: impl__FormattedStringPart_53111<[i8; 26]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 44]>,
    parts_4: impl__FormattedStringPart_e418b<usize>,
    parts_5: impl__FormattedStringPart_53111<[i8; 2]>,
) -> __Cr_array_b7f31<i8, 110> {
    rt::local!(message, __Cr_array_b7f31<i8, 110>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 110>::data(message),
        110,
        (*FormattedString_i8_array_usize_866e_kFormat.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    rt::check!(characters >= 0 && characters < 110, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_38_b37f_plain(p0: usize, p1: u32) -> __Cr_array_b7f31<i8, 38> {
    PrintFormattedStringToArray_kFormat_38_b37f(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_38_b37f(
    parts: impl__FormattedStringPart_53111<[i8; 28]>,
    parts_2: impl__FormattedStringPart_e418b<u32>,
) -> __Cr_array_b7f31<i8, 38> {
    rt::local!(message, __Cr_array_b7f31<i8, 38>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 38>::data(message),
        38,
        (*FormattedString_i8_array_u32_kFormat.p()).data(),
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
) -> __Cr_array_b7f31<i8, 108> {
    PrintFormattedStringToArray_kFormat_108_e224(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_108_e224(
    parts: impl__FormattedStringPart_53111<[i8; 31]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 37]>,
    parts_4: impl__FormattedStringPart_e418b<usize>,
    parts_5: impl__FormattedStringPart_53111<[i8; 2]>,
) -> __Cr_array_b7f31<i8, 108> {
    rt::local!(message, __Cr_array_b7f31<i8, 108>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 108>::data(message),
        108,
        (*FormattedString_i8_array_usize_399e_kFormat.p()).data(),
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
) -> __Cr_array_b7f31<i8, 93> {
    PrintFormattedStringToArray_kFormat_93_39e3(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_93_39e3(
    parts: impl__FormattedStringPart_53111<[i8; 34]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 19]>,
    parts_4: impl__FormattedStringPart_e418b<usize>,
    parts_5: impl__FormattedStringPart_53111<[i8; 2]>,
) -> __Cr_array_b7f31<i8, 93> {
    rt::local!(message, __Cr_array_b7f31<i8, 93>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 93>::data(message),
        93,
        (*FormattedString_i8_array_usize_1dd6_kFormat.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    rt::check!(characters >= 0 && characters < 93, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_73_ae33_plain(
    p0: usize,
    p1: usize,
    p2: usize,
) -> __Cr_array_b7f31<i8, 73> {
    PrintFormattedStringToArray_kFormat_73_ae33(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_73_ae33(
    parts: impl__FormattedStringPart_53111<[i8; 47]>,
    parts_2: impl__FormattedStringPart_e418b<usize>,
    parts_3: impl__FormattedStringPart_53111<[i8; 7]>,
) -> __Cr_array_b7f31<i8, 73> {
    rt::local!(message, __Cr_array_b7f31<i8, 73>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 73>::data(message),
        73,
        (*base_FormattedString_i8_array_usize_i8_array_kFormat_85f21.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 73, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

/// `FormattedString` allows to format strings with statically known number and
/// type of constituents.
/// The class stores all values that should be printed, and generates the final
/// string via `SNPrintF` into a `std::array`, without any dynamic memory
/// allocation. The format string is computed statically.
/// This makes this class not only very performant, but also suitable for
/// situations where we do not want to perform any memory allocation (like for
/// reporting OOM or fatal errors).
///
/// Use like this:
///   auto message = FormattedString{} << "Cannot allocate " << size << " bytes";
///   V8::FatalProcessOutOfMemory(nullptr, message.PrintToArray().data());
///
/// This code is compiled into the equivalent of
///   std::array<char, 34> message_arr;
///   int chars = SNPrintF(message_arr.data(), 34, "%s%d%s", "Cannot allocate ",
///                        size, " bytes");
///   CHECK(chars >= 0 && chars < 34);
///   V8::FatalProcessOutOfMemory(nullptr, message_arr.data());
#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_04b8e {
    pub parts_: __Cr_tuple_ae173,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_b3fe7<Ts0, Ts1, Ts2, T> {
    pub parts_: __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<Ts0>,
        impl__FormattedStringPart_e418b<Ts1>,
        impl__FormattedStringPart_53111<Ts2>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        T,
    >,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2)>,
}

#[cfg(feature = "unittests")]
pub type FormattedString_i8_array_i32_84de = base_FormattedString_b3fe7<[i8; 10], i32, [i8; 6], __tuple_impl_982b>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_4f371<Ts0, Ts1, Ts2, Ts3, T> {
    pub parts_: __Cr_tuple_78ba7<
        impl__FormattedStringPart_53111<Ts0>,
        impl__FormattedStringPart_e418b<Ts1>,
        impl__FormattedStringPart_53111<Ts2>,
        impl__FormattedStringPart_e418b<Ts3>,
        T,
    >,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3)>,
}

#[cfg(feature = "unittests")]
pub type FormattedString_i8_array_i32_i8_array_usize =
    base_FormattedString_4f371<[i8; 10], i32, [i8; 6], usize, __tuple_impl_0f3a>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_9c41b<Ts0, Ts1, Ts2, T, U, V, W> {
    pub parts_: __Cr_tuple_5e5fd<T, U, V, W>,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, T, U, V)>,
}

#[cfg(feature = "unittests")]
pub type FormattedString_i8_array_i32_i8_array = base_FormattedString_9c41b<
    [i8; 10],
    i32,
    [i8; 6],
    impl__FormattedStringPart_53111<[i8; 10]>,
    impl__FormattedStringPart_e418b<i32>,
    impl__FormattedStringPart_53111<[i8; 6]>,
    __tuple_impl_29c9,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_81b8d<Ts0, Ts1, T, U, V> {
    pub parts_: __Cr_tuple_273e7<T, U, V>,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, T, U)>,
}

#[cfg(feature = "unittests")]
pub type FormattedString_i8_array_i32 = base_FormattedString_81b8d<
    [i8; 10],
    i32,
    impl__FormattedStringPart_53111<[i8; 10]>,
    impl__FormattedStringPart_e418b<i32>,
    __tuple_impl_e209,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_FormattedString_a08dd<Ts0, T> {
    pub parts_: __Cr_tuple_39ed7<T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

pub type base_FormattedString_i8_array_8be71 =
    base_FormattedString_a08dd<[i8; 10], impl__FormattedStringPart_53111<[i8; 10]>>;

pub type FormattedString_i8_array_usize_i8_array_u32 =
    base_FormattedString_4f371<[i8; 13], usize, [i8; 11], u32, __tuple_impl_7958>;

pub type base_FormattedString_i8_array_usize_i8_array_24c8d = base_FormattedString_9c41b<
    [i8; 13],
    usize,
    [i8; 11],
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 11]>,
    __tuple_impl_5d78,
>;

pub type base_FormattedString_i8_array_usize_i8_array_ed8e1 = base_FormattedString_9c41b<
    [i8; 13],
    usize,
    [i8; 24],
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 24]>,
    __tuple_impl_a089,
>;

pub type base_FormattedString_i8_array_usize_i8_array_47afb = base_FormattedString_9c41b<
    [i8; 13],
    usize,
    [i8; 26],
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 26]>,
    __tuple_impl_b6e8,
>;

pub type base_FormattedString_i8_array_usize_8d4bb = base_FormattedString_81b8d<
    [i8; 13],
    usize,
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_1da5,
>;

pub type base_FormattedString_i8_array_7268a =
    base_FormattedString_a08dd<[i8; 13], impl__FormattedStringPart_53111<[i8; 13]>>;

pub type base_FormattedString_i8_array_usize_08842 = base_FormattedString_81b8d<
    [i8; 14],
    usize,
    impl__FormattedStringPart_53111<[i8; 14]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_29d1,
>;

pub type base_FormattedString_i8_array_b9625 =
    base_FormattedString_a08dd<[i8; 14], impl__FormattedStringPart_53111<[i8; 14]>>;

pub type base_FormattedString_i8_array_usize_i8_array_usize_7d710 =
    base_FormattedString_4f371<[i8; 18], usize, [i8; 21], usize, __tuple_impl_1729>;

pub type base_FormattedString_i8_array_usize_i8_array_d0b39 = base_FormattedString_9c41b<
    [i8; 18],
    usize,
    [i8; 21],
    impl__FormattedStringPart_53111<[i8; 18]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 21]>,
    __tuple_impl_ff62,
>;

pub type base_FormattedString_i8_array_usize_31eb7 = base_FormattedString_81b8d<
    [i8; 18],
    usize,
    impl__FormattedStringPart_53111<[i8; 18]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_02fc,
>;

pub type base_FormattedString_i8_array_4aff1 =
    base_FormattedString_a08dd<[i8; 18], impl__FormattedStringPart_53111<[i8; 18]>>;

pub type FormattedString_i8_array_usize_866e = base_FormattedString_b3fe7<[i8; 26], usize, [i8; 44], __tuple_impl_1a0d>;

pub type base_FormattedString_i8_array_usize_i8_array_usize_61fd2 =
    base_FormattedString_4f371<[i8; 26], usize, [i8; 44], usize, __tuple_impl_0795>;

pub type base_FormattedString_i8_array_usize_i8_array_a9a0a = base_FormattedString_9c41b<
    [i8; 26],
    usize,
    [i8; 44],
    impl__FormattedStringPart_53111<[i8; 26]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 44]>,
    __tuple_impl_ec24,
>;

pub type base_FormattedString_i8_array_usize_3b078 = base_FormattedString_81b8d<
    [i8; 26],
    usize,
    impl__FormattedStringPart_53111<[i8; 26]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_1d0a,
>;

pub type base_FormattedString_i8_array_2cbb2 =
    base_FormattedString_a08dd<[i8; 26], impl__FormattedStringPart_53111<[i8; 26]>>;

pub type FormattedString_i8_array_u32 = base_FormattedString_81b8d<
    [i8; 28],
    u32,
    impl__FormattedStringPart_53111<[i8; 28]>,
    impl__FormattedStringPart_e418b<u32>,
    __tuple_impl_749f,
>;

pub type base_FormattedString_i8_array_2d03c =
    base_FormattedString_a08dd<[i8; 28], impl__FormattedStringPart_53111<[i8; 28]>>;

pub type FormattedString_i8_array_usize_399e = base_FormattedString_b3fe7<[i8; 31], usize, [i8; 37], __tuple_impl_8d6a>;

pub type base_FormattedString_i8_array_usize_i8_array_usize_94e51 =
    base_FormattedString_4f371<[i8; 31], usize, [i8; 37], usize, __tuple_impl_4860>;

pub type base_FormattedString_i8_array_usize_i8_array_80684 = base_FormattedString_9c41b<
    [i8; 31],
    usize,
    [i8; 37],
    impl__FormattedStringPart_53111<[i8; 31]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 37]>,
    __tuple_impl_2438,
>;

pub type base_FormattedString_i8_array_usize_52725 = base_FormattedString_81b8d<
    [i8; 31],
    usize,
    impl__FormattedStringPart_53111<[i8; 31]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_83ab,
>;

pub type base_FormattedString_i8_array_8a67d =
    base_FormattedString_a08dd<[i8; 31], impl__FormattedStringPart_53111<[i8; 31]>>;

pub type FormattedString_i8_array_usize_1dd6 = base_FormattedString_b3fe7<[i8; 34], usize, [i8; 19], __tuple_impl_7615>;

pub type base_FormattedString_i8_array_usize_i8_array_usize_d6244 =
    base_FormattedString_4f371<[i8; 34], usize, [i8; 19], usize, __tuple_impl_72a0>;

pub type base_FormattedString_i8_array_usize_i8_array_e2976 = base_FormattedString_9c41b<
    [i8; 34],
    usize,
    [i8; 19],
    impl__FormattedStringPart_53111<[i8; 34]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 19]>,
    __tuple_impl_e63e,
>;

pub type base_FormattedString_i8_array_usize_b117b = base_FormattedString_81b8d<
    [i8; 34],
    usize,
    impl__FormattedStringPart_53111<[i8; 34]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_dd02,
>;

pub type base_FormattedString_i8_array_67e40 =
    base_FormattedString_a08dd<[i8; 34], impl__FormattedStringPart_53111<[i8; 34]>>;

pub type base_FormattedString_i8_array_usize_i8_array_ee7e3 = base_FormattedString_9c41b<
    [i8; 47],
    usize,
    [i8; 7],
    impl__FormattedStringPart_53111<[i8; 47]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 7]>,
    __tuple_impl_9578,
>;

pub type base_FormattedString_i8_array_usize_b795f = base_FormattedString_81b8d<
    [i8; 47],
    usize,
    impl__FormattedStringPart_53111<[i8; 47]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_7755,
>;

pub type base_FormattedString_i8_array_924cd =
    base_FormattedString_a08dd<[i8; 47], impl__FormattedStringPart_53111<[i8; 47]>>;

pub type base_FormattedString_i8_array_93eb6 =
    base_FormattedString_a08dd<[i8; 4], impl__FormattedStringPart_53111<[i8; 4]>>;

pub type FormattedString_i32 = base_FormattedString_a08dd<i32, impl__FormattedStringPart_e418b<i32>>;

#[cfg(feature = "unittests")]
pub type FormattedString_u32_i8_array_usize = base_FormattedString_9c41b<
    u32,
    [i8; 5],
    usize,
    impl__FormattedStringPart_e418b<u32>,
    impl__FormattedStringPart_53111<[i8; 5]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_a00f,
>;

#[cfg(feature = "unittests")]
pub type FormattedString_u32_i8_array = base_FormattedString_81b8d<
    u32,
    [i8; 5],
    impl__FormattedStringPart_e418b<u32>,
    impl__FormattedStringPart_53111<[i8; 5]>,
    __tuple_impl_5f5d,
>;

pub type FormattedString_u32 = base_FormattedString_a08dd<u32, impl__FormattedStringPart_e418b<u32>>;

pub type FormattedString_usize = base_FormattedString_a08dd<usize, impl__FormattedStringPart_e418b<usize>>;

pub static FormattedString_i8_array_usize_i8_array_u32_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_kFormatPart_559c_array.p() as *const i8,
        __size_: 9,
        _of: std::marker::PhantomData,
    });

pub static base_FormattedString_i8_array_usize_i8_array_kFormat_5e01f: rt::Const<
    basic_string_view<i8, char_traits_i8>,
> = rt::Const::new(basic_string_view::<i8, char_traits_i8> {
    __data_: JoinedStringViews_kFormatPart_c9d5_array.p() as *const i8,
    __size_: 7,
    _of: std::marker::PhantomData,
});

pub static base_FormattedString_i8_array_usize_i8_array_kFormat_7b037: rt::Const<
    basic_string_view<i8, char_traits_i8>,
> = rt::Const::new(basic_string_view::<i8, char_traits_i8> {
    __data_: JoinedStringViews_kFormatPart_13b6_array.p() as *const i8,
    __size_: 7,
    _of: std::marker::PhantomData,
});

pub static FormattedString_i8_array_usize_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: impl__JoinedStringViews_kFormatPart_kFormatPart_array_e038e.p() as *const i8,
        __size_: 5,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i8_array_usize_i8_array_usize_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_kFormatPart_751f_array.p() as *const i8,
        __size_: 10,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i8_array_usize_866e_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_array.p() as *const i8,
        __size_: 12,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i8_array_u32_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: impl__JoinedStringViews_kFormatPart_kFormatPart_array_f3faf.p() as *const i8,
        __size_: 4,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i8_array_usize_399e_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_array.p() as *const i8,
        __size_: 12,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i8_array_usize_1dd6_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_array.p() as *const i8,
        __size_: 12,
        _of: std::marker::PhantomData,
    });

pub static base_FormattedString_i8_array_usize_i8_array_kFormat_85f21: rt::Const<
    basic_string_view<i8, char_traits_i8>,
> = rt::Const::new(basic_string_view::<i8, char_traits_i8> {
    __data_: JoinedStringViews_kFormatPart_7668_array.p() as *const i8,
    __size_: 7,
    _of: std::marker::PhantomData,
});

impl base_FormattedString_04b8e {
    #[inline]
    pub unsafe fn new() -> Self { Self { parts_: rt::room!(__Cr_tuple_ae173) } }

    /// Add one more part to the FormattedString. Only allowed on r-value ref (i.e.
    /// temporary object) to avoid misuse like `FormattedString<> str; str << 3;`
    /// instead of `auto str = FormattedString{} << 3;`.
    #[inline]
    pub unsafe fn op_shl_i8_array_ref<const N: usize>(
        this: *const Self,
        t: *const [i8; N],
    ) -> base_FormattedString_a08dd<[i8; N], impl__FormattedStringPart_53111<[i8; N]>> {
        base_FormattedString_a08dd::<[i8; N], impl__FormattedStringPart_53111<[i8; N]>>::new(tuple_cat::<
            impl__FormattedStringPart_53111<[i8; N]>,
        >(
            (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; N]>>(
                impl__FormattedStringPart_53111::<[i8; N]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }

    #[inline]
    pub unsafe fn op_shl<T: Copy>(
        this: *const Self,
        t: T,
    ) -> base_FormattedString_a08dd<T, impl__FormattedStringPart_e418b<T>> {
        base_FormattedString_a08dd::<T, impl__FormattedStringPart_e418b<T>>::new(tuple_cat::<
            impl__FormattedStringPart_e418b<T>,
        >(
            (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<T>>(impl__FormattedStringPart_e418b::<
                T,
            > {
                value: t,
            }),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_24c8d {
    #[inline]
    pub unsafe fn op_shl_u32_ref(this: *const Self, t: u32) -> FormattedString_i8_array_usize_i8_array_u32 {
        FormattedString_i8_array_usize_i8_array_u32::new(tuple_cat_b854(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<u32>>(
                impl__FormattedStringPart_e418b::<u32> { value: t },
            ),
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
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 11]>>(
                impl__FormattedStringPart_53111::<[i8; 11]> { value: t as *const i8, _of: std::marker::PhantomData },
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
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 24]>>(
                impl__FormattedStringPart_53111::<[i8; 24]> { value: t as *const i8, _of: std::marker::PhantomData },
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
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 26]>>(
                impl__FormattedStringPart_53111::<[i8; 26]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_7268a {
    #[inline]
    pub unsafe fn base_op_shl_usize_usize_ref_const_159_dd6b2(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_8d4bb {
        base_FormattedString_i8_array_usize_8d4bb::new(tuple_cat_1784(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_b9625 {
    #[inline]
    pub unsafe fn base_op_shl_usize_usize_ref_const_159_93ffd(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_08842 {
        base_FormattedString_i8_array_usize_08842::new(tuple_cat_cd52(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_d0b39 {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_a47f6(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_7d710 {
        base_FormattedString_i8_array_usize_i8_array_usize_7d710::new(tuple_cat_47fe(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_31eb7 {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_07d86(
        this: *const Self,
        t: *const [i8; 21],
    ) -> base_FormattedString_i8_array_usize_i8_array_d0b39 {
        base_FormattedString_i8_array_usize_i8_array_d0b39::new(tuple_cat_9684(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 21]>>(
                impl__FormattedStringPart_53111::<[i8; 21]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_4aff1 {
    #[inline]
    pub unsafe fn base_op_shl_usize_usize_ref_const_159_1e15d(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_31eb7 {
        base_FormattedString_i8_array_usize_31eb7::new(tuple_cat_22d8(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_61fd2 {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_80a9f(
        this: *const Self,
        t: *const [i8; 2],
    ) -> FormattedString_i8_array_usize_866e {
        FormattedString_i8_array_usize_866e::new(tuple_cat_6468(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 2]>>(
                impl__FormattedStringPart_53111::<[i8; 2]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_a9a0a {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_04b6a(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_61fd2 {
        base_FormattedString_i8_array_usize_i8_array_usize_61fd2::new(tuple_cat_c41c(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_3b078 {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_b853c(
        this: *const Self,
        t: *const [i8; 44],
    ) -> base_FormattedString_i8_array_usize_i8_array_a9a0a {
        base_FormattedString_i8_array_usize_i8_array_a9a0a::new(tuple_cat_eed1(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 44]>>(
                impl__FormattedStringPart_53111::<[i8; 44]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_2cbb2 {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_5ef5e(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_3b078 {
        base_FormattedString_i8_array_usize_3b078::new(tuple_cat_5bf9(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_2d03c {
    #[inline]
    pub unsafe fn op_shl_u32(this: *const Self, t: u32) -> FormattedString_i8_array_u32 {
        FormattedString_i8_array_u32::new(tuple_cat_74d9(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<u32>>(
                impl__FormattedStringPart_e418b::<u32> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_94e51 {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_4e249(
        this: *const Self,
        t: *const [i8; 2],
    ) -> FormattedString_i8_array_usize_399e {
        FormattedString_i8_array_usize_399e::new(tuple_cat_b84f(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 2]>>(
                impl__FormattedStringPart_53111::<[i8; 2]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_80684 {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_274f8(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_94e51 {
        base_FormattedString_i8_array_usize_i8_array_usize_94e51::new(tuple_cat_8f99(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_52725 {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_dd5c9(
        this: *const Self,
        t: *const [i8; 37],
    ) -> base_FormattedString_i8_array_usize_i8_array_80684 {
        base_FormattedString_i8_array_usize_i8_array_80684::new(tuple_cat_c666(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 37]>>(
                impl__FormattedStringPart_53111::<[i8; 37]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_8a67d {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_7e66c(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_52725 {
        base_FormattedString_i8_array_usize_52725::new(tuple_cat_b8a4(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_d6244 {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_ae33b(
        this: *const Self,
        t: *const [i8; 2],
    ) -> FormattedString_i8_array_usize_1dd6 {
        FormattedString_i8_array_usize_1dd6::new(tuple_cat_dfcc(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 2]>>(
                impl__FormattedStringPart_53111::<[i8; 2]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_i8_array_e2976 {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_856f8(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_i8_array_usize_d6244 {
        base_FormattedString_i8_array_usize_i8_array_usize_d6244::new(tuple_cat_b791(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_b117b {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_1845d(
        this: *const Self,
        t: *const [i8; 19],
    ) -> base_FormattedString_i8_array_usize_i8_array_e2976 {
        base_FormattedString_i8_array_usize_i8_array_e2976::new(tuple_cat_00ca(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 19]>>(
                impl__FormattedStringPart_53111::<[i8; 19]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_67e40 {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_41fdf(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_b117b {
        base_FormattedString_i8_array_usize_b117b::new(tuple_cat_d33c(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_usize_b795f {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_76430(
        this: *const Self,
        t: *const [i8; 7],
    ) -> base_FormattedString_i8_array_usize_i8_array_ee7e3 {
        base_FormattedString_i8_array_usize_i8_array_ee7e3::new(tuple_cat_0048(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 7]>>(
                impl__FormattedStringPart_53111::<[i8; 7]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_924cd {
    #[inline]
    pub unsafe fn base_op_shl_usize_ref_usize_ref_const_159_19dc0(
        this: *const Self,
        t: usize,
    ) -> base_FormattedString_i8_array_usize_b795f {
        base_FormattedString_i8_array_usize_b795f::new(tuple_cat_5990(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl FormattedString_i8_array_usize_i8_array_u32 {
    /// Print this FormattedString into an array. Does not allocate any dynamic
    /// memory. The result lives on the stack of the caller.
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_45480(this: *const Self) -> __Cr_array_b7f31<i8, 53> {
        apply_fn_ref_0a92(Some(PrintFormattedStringToArray_kFormat_53_a5ce_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_usize_i8_array_ed8e1 {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_99a30(this: *const Self) -> __Cr_array_b7f31<i8, 56> {
        __Cr_apply_fn_ref_T_1370_afd89::<56, 13, 24>(
            Some(PrintFormattedStringToArray_kFormat_56_e55f_plain),
            &raw const (*this).parts_,
        )
    }
}

impl base_FormattedString_i8_array_usize_i8_array_47afb {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_e301e(this: *const Self) -> __Cr_array_b7f31<i8, 58> {
        __Cr_apply_fn_ref_T_1370_afd89::<58, 13, 26>(
            Some(PrintFormattedStringToArray_kFormat_58_3289_plain),
            &raw const (*this).parts_,
        )
    }
}

impl base_FormattedString_i8_array_usize_08842 {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_454e9(this: *const Self) -> __Cr_array_b7f31<i8, 34> {
        apply_fn_ref_3ced(Some(PrintFormattedStringToArray_kFormat_34_f1e4_plain), &raw const (*this).parts_)
    }
}

impl base_FormattedString_i8_array_usize_i8_array_usize_7d710 {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_28f4f(this: *const Self) -> __Cr_array_b7f31<i8, 78> {
        apply_fn_ref_2368(Some(PrintFormattedStringToArray_kFormat_78_801c_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_usize_866e {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_07925(this: *const Self) -> __Cr_array_b7f31<i8, 110> {
        __Cr_apply_fn_ref_T_1370_0cb4b::<110, 26, 44>(
            Some(PrintFormattedStringToArray_kFormat_110_c17d_plain),
            &raw const (*this).parts_,
        )
    }
}

impl FormattedString_i8_array_u32 {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_1a523(this: *const Self) -> __Cr_array_b7f31<i8, 38> {
        apply_fn_ref_b73f(Some(PrintFormattedStringToArray_kFormat_38_b37f_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i8_array_usize_399e {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_7adae(this: *const Self) -> __Cr_array_b7f31<i8, 108> {
        __Cr_apply_fn_ref_T_1370_0cb4b::<108, 31, 37>(
            Some(PrintFormattedStringToArray_kFormat_108_e224_plain),
            &raw const (*this).parts_,
        )
    }
}

impl FormattedString_i8_array_usize_1dd6 {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_d6638(this: *const Self) -> __Cr_array_b7f31<i8, 93> {
        __Cr_apply_fn_ref_T_1370_0cb4b::<93, 34, 19>(
            Some(PrintFormattedStringToArray_kFormat_93_39e3_plain),
            &raw const (*this).parts_,
        )
    }
}

impl base_FormattedString_i8_array_usize_i8_array_ee7e3 {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_0c35f(this: *const Self) -> __Cr_array_b7f31<i8, 73> {
        __Cr_apply_fn_ref_T_1370_afd89::<73, 47, 7>(
            Some(PrintFormattedStringToArray_kFormat_73_ae33_plain),
            &raw const (*this).parts_,
        )
    }
}

impl<const N: usize, Ts1: Copy, const M: usize, T: Copy> base_FormattedString_b3fe7<[i8; N], Ts1, [i8; M], T> {
    #[inline]
    pub unsafe fn new(
        parts: __Cr_tuple_616ed<
            impl__FormattedStringPart_53111<[i8; N]>,
            impl__FormattedStringPart_e418b<Ts1>,
            impl__FormattedStringPart_53111<[i8; M]>,
            impl__FormattedStringPart_e418b<usize>,
            impl__FormattedStringPart_53111<[i8; 2]>,
            T,
        >,
    ) -> Self {
        Self { parts_: parts, _of: std::marker::PhantomData }
    }
}

impl<const N: usize, Ts1: Copy, const M: usize, Ts3: Copy, T: Copy>
    base_FormattedString_4f371<[i8; N], Ts1, [i8; M], Ts3, T>
{
    #[inline]
    pub unsafe fn new(
        parts: __Cr_tuple_78ba7<
            impl__FormattedStringPart_53111<[i8; N]>,
            impl__FormattedStringPart_e418b<Ts1>,
            impl__FormattedStringPart_53111<[i8; M]>,
            impl__FormattedStringPart_e418b<Ts3>,
            T,
        >,
    ) -> Self {
        Self { parts_: parts, _of: std::marker::PhantomData }
    }
}

impl<Ts0: Copy, Ts1: Copy, Ts2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    base_FormattedString_9c41b<Ts0, Ts1, Ts2, T, U, V, W>
{
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_5e5fd<T, U, V, W>) -> Self {
        Self { parts_: parts, _of: std::marker::PhantomData }
    }
}

impl<Ts0: Copy, Ts1: Copy, T: Copy, U: Copy, V: Copy> base_FormattedString_81b8d<Ts0, Ts1, T, U, V> {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_273e7<T, U, V>) -> Self {
        Self { parts_: parts, _of: std::marker::PhantomData }
    }
}

impl<Ts0: Copy, T: Copy> base_FormattedString_a08dd<Ts0, T> {
    #[inline]
    pub unsafe fn new(parts: __Cr_tuple_39ed7<T>) -> Self { Self { parts_: parts, _of: std::marker::PhantomData } }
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
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).str_); }

    #[inline]
    pub unsafe fn ctor_Handle_HeapObject(this: *mut Self, value: *const Handle<HeapObject>) {
        string::ctor(&raw mut (*this).str_);
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl_HeapObject(s as *mut ostream, *value);
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), s);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).str_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor_Handle_Map(this: *mut Self, value: *const Handle<Map>) {
        string::ctor(&raw mut (*this).str_);
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        crate::src::handles::handles::op_shl::<Map>(s as *mut ostream, *value);
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), s);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).str_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor_Tagged_Object(this: *mut Self, value: *const Tagged_Object) {
        string::ctor(&raw mut (*this).str_);
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl_Tagged_Object(s as *mut ostream, *value);
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), s);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).str_, t_1.live());
        }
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
    for c in rt::values(
        string::__Cr_begin_const_a7072(&raw const (*e).str_).__i_,
        string::__Cr_end_const_83253(&raw const (*e).str_).__i_,
    ) {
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
