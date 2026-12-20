// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/string-format.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_apply_fn_ref_T_1370_ebe09, __Cr_make_tuple_T_1148_7d1d1};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{
    FormattedString_i32, FormattedString_i8_array_i32, FormattedString_i8_array_i32_84de,
    FormattedString_i8_array_i32_i8_array, FormattedString_i8_array_i32_i8_array_usize, FormattedString_u32,
    FormattedString_u32_i8_array, FormattedString_u32_i8_array_usize, FormattedString_usize,
    base_FormattedString_04b8e, base_FormattedString_i8_array_8be71, base_FormattedString_i8_array_93eb6,
    impl__FormattedStringPart_53111, impl__FormattedStringPart_e418b,
};
use crate::test_::unittests::copies::lib::tuple::{
    apply_fn_ref_a323, apply_fn_ref_eab1, apply_fn_ref_tuple_ref, tuple_cat_3bca, tuple_cat_65bb, tuple_cat_75b5,
    tuple_cat_ab79, tuple_cat_d6ff, tuple_cat_fe19,
};

/// Store in an array with static linkage, so we can reference it from the
/// {std::string_view} below.
pub static JoinedStringViews_array: rt::Const<__Cr_array_b7f31<i8, 1>> = rt::Const::new(rt::zeroed());

pub static JoinedStringViews_kFormatPart_73e0_array: rt::Const<__Cr_array_b7f31<i8, 12>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 12> { __elems_: rt::chars(b"%s%d%s%lu%s") });

pub static impl__JoinedStringViews_kFormatPart_array_dcab9: rt::Const<__Cr_array_b7f31<i8, 3>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 3> { __elems_: rt::chars(b"%s") });

pub static impl__JoinedStringViews_kFormatPart_array_4ec0a: rt::Const<__Cr_array_b7f31<i8, 3>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 3> { __elems_: rt::chars(b"%d") });

pub static JoinedStringViews_kFormatPart_a137_array: rt::Const<__Cr_array_b7f31<i8, 8>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 8> { __elems_: rt::chars(b"%u%s%lu") });

pub static impl__JoinedStringViews_kFormatPart_array_a5524: rt::Const<__Cr_array_b7f31<i8, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 4> { __elems_: rt::chars(b"%lu") });

impl impl__FormattedStringPart_e418b<i32> {
    pub const impl__kIs64Bit_b436a: bool = size_of::<i32>() == 8;

    pub const kIsSigned: bool = true;

    pub const impl__kMaxLen_0f3d7: i32 =
        if Self::impl__kIs64Bit_b436a { 20 } else { 10 } + if Self::kIsSigned { 1 } else { 0 };
}

impl impl__FormattedStringPart_e418b<u32> {
    pub const impl__kIs64Bit_e7e16: bool = size_of::<u32>() == 8;

    pub const impl__kMaxLen_d2032: i32 =
        if Self::impl__kIs64Bit_e7e16 { 20 } else { 10 } + if kIsSigned { 1 } else { 0 };
}

impl impl__FormattedStringPart_e418b<usize> {
    pub const impl__kIs64Bit_36d4a: bool = size_of::<usize>() == 8;

    pub const impl__kMaxLen_c67f7: i32 =
        if Self::impl__kIs64Bit_36d4a { 20 } else { 10 } + if kIsSigned { 1 } else { 0 };
}

pub const kIsSigned: bool = false;

impl impl__FormattedStringPart_53111<[i8; 10]> {
    pub const impl__kCharArraySize_01346: usize = 10;

    pub const impl__kMaxLen_dfaaf: i32 = (Self::impl__kCharArraySize_01346 - 1) as i32;
}

impl impl__FormattedStringPart_53111<[i8; 2]> {
    pub const impl__kCharArraySize_d3e83: usize = 2;

    pub const impl__kMaxLen_9610e: i32 = (Self::impl__kCharArraySize_d3e83 - 1) as i32;
}

impl impl__FormattedStringPart_53111<[i8; 5]> {
    pub const impl__kCharArraySize_d1059: usize = 5;

    pub const impl__kMaxLen_20c13: i32 = (Self::impl__kCharArraySize_d1059 - 1) as i32;
}

impl impl__FormattedStringPart_53111<[i8; 6]> {
    pub const impl__kCharArraySize_982ca: usize = 6;

    pub const impl__kMaxLen_26586: i32 = (Self::impl__kCharArraySize_982ca - 1) as i32;
}

pub unsafe fn PrintFormattedStringToArray_kFormat_1() -> __Cr_array_b7f31<i8, 1> {
    let mut message = rt::room!(__Cr_array_b7f31<i8, 1>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    *__Cr_array_b7f31::<i8, 1>::op_index(&raw mut message, 0) = 0;
    message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_47_0b95_plain(
    p0: usize,
    p1: u32,
    p2: usize,
    p3: usize,
    p4: usize,
) -> __Cr_array_b7f31<i8, 47> {
    PrintFormattedStringToArray_kFormat_47_0b95(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn PrintFormattedStringToArray_kFormat_47_0b95(
    parts: impl__FormattedStringPart_53111<[i8; 10]>,
    parts_2: impl__FormattedStringPart_e418b<i32>,
    parts_3: impl__FormattedStringPart_53111<[i8; 6]>,
    parts_4: impl__FormattedStringPart_e418b<usize>,
    parts_5: impl__FormattedStringPart_53111<[i8; 2]>,
) -> __Cr_array_b7f31<i8, 47> {
    rt::local!(message, __Cr_array_b7f31<i8, 47>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 47>::data(message),
        47,
        (*FormattedString_i8_array_i32_84de_kFormat.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value, parts_4.value, parts_5.value),
    );
    rt::check!(characters >= 0 && characters < 47, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_4_2fde_plain(p0: usize) -> __Cr_array_b7f31<i8, 4> {
    PrintFormattedStringToArray_kFormat_4_2fde(rt::same_bytes(p0))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_4_2fde(
    parts: impl__FormattedStringPart_53111<[i8; 4]>,
) -> __Cr_array_b7f31<i8, 4> {
    let mut message = rt::room!(__Cr_array_b7f31<i8, 4>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 4>::data(&raw mut message),
        4,
        (*FormattedString_i8_array_kFormat.p()).data(),
        rt::va!(parts.value),
    );
    rt::check!(characters >= 0 && characters < 4, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_12_fad0_plain(p0: u32) -> __Cr_array_b7f31<i8, 12> {
    PrintFormattedStringToArray_kFormat_12_fad0(rt::same_bytes(p0))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_12_fad0(
    parts: impl__FormattedStringPart_e418b<i32>,
) -> __Cr_array_b7f31<i8, 12> {
    rt::local!(message, __Cr_array_b7f31<i8, 12>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 12>::data(message),
        12,
        (*FormattedString_i32_kFormat.p()).data(),
        rt::va!(parts.value),
    );
    rt::check!(characters >= 0 && characters < 12, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_35_18ed_plain(
    p0: u32,
    p1: usize,
    p2: usize,
) -> __Cr_array_b7f31<i8, 35> {
    PrintFormattedStringToArray_kFormat_35_18ed(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_35_18ed(
    parts: impl__FormattedStringPart_e418b<u32>,
    parts_2: impl__FormattedStringPart_53111<[i8; 5]>,
    parts_3: impl__FormattedStringPart_e418b<usize>,
) -> __Cr_array_b7f31<i8, 35> {
    rt::local!(message, __Cr_array_b7f31<i8, 35>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 35>::data(message),
        35,
        (*FormattedString_u32_i8_array_usize_kFormat.p()).data(),
        rt::va!(parts.value, parts_2.value, parts_3.value),
    );
    rt::check!(characters >= 0 && characters < 35, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

pub unsafe fn PrintFormattedStringToArray_kFormat_21_4459_plain(p0: usize) -> __Cr_array_b7f31<i8, 21> {
    PrintFormattedStringToArray_kFormat_21_4459(rt::same_bytes(p0))
}

pub unsafe fn PrintFormattedStringToArray_kFormat_21_4459(
    parts: impl__FormattedStringPart_e418b<usize>,
) -> __Cr_array_b7f31<i8, 21> {
    rt::local!(message, __Cr_array_b7f31<i8, 21>);
    // Add a special case for empty strings, because compilers complain about
    // empty format strings.
    let characters = OS::SNPrintF(
        __Cr_array_b7f31::<i8, 21>::data(message),
        21,
        (*FormattedString_usize_kFormat.p()).data(),
        rt::va!(parts.value),
    );
    rt::check!(characters >= 0 && characters < 21, V8_Fatal, c"characters >= 0 && characters < kMaxLen");
    *message
}

impl base_FormattedString_04b8e {
    pub const kMaxLen: i32 = 1;

    /// Print this FormattedString into an array. Does not allocate any dynamic
    /// memory. The result lives on the stack of the caller.
    #[inline(always)]
    pub unsafe fn PrintToArray(this: *const Self) -> __Cr_array_b7f31<i8, 1> {
        apply_fn_ref_tuple_ref(Some(PrintFormattedStringToArray_kFormat_1), (*this).parts_)
    }
}

pub static FormattedString_kMaxLen_: rt::Const<i32> = rt::Const::new(base_FormattedString_04b8e::kMaxLen);

impl FormattedString_i8_array_i32_84de {
    pub const kMaxLen: i32 = 1
        + impl__FormattedStringPart_53111::<[i8; 10]>::impl__kMaxLen_dfaaf
        + impl__FormattedStringPart_e418b::<i32>::impl__kMaxLen_0f3d7
        + impl__FormattedStringPart_53111::<[i8; 6]>::impl__kMaxLen_26586
        + impl__FormattedStringPart_e418b::<usize>::impl__kMaxLen_c67f7
        + impl__FormattedStringPart_53111::<[i8; 2]>::impl__kMaxLen_9610e;

    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_63096(this: *const Self) -> __Cr_array_b7f31<i8, 47> {
        apply_fn_ref_eab1(Some(PrintFormattedStringToArray_kFormat_47_0b95_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_i32 {
    pub const base_kMaxLen_7b9e2: i32 = 1 + impl__FormattedStringPart_e418b::<i32>::impl__kMaxLen_0f3d7;

    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_d41a9(this: *const Self) -> __Cr_array_b7f31<i8, 12> {
        __Cr_apply_fn_ref_T_1370_ebe09::<u32, 12, impl__FormattedStringPart_e418b<i32>>(
            Some(PrintFormattedStringToArray_kFormat_12_fad0_plain),
            &raw const (*this).parts_,
        )
    }
}

pub static FormattedString_i32_kMaxLen_: rt::Const<i32> = rt::Const::new(FormattedString_i32::base_kMaxLen_7b9e2);

impl FormattedString_u32_i8_array_usize {
    pub const kMaxLen: i32 = 1
        + impl__FormattedStringPart_e418b::<u32>::impl__kMaxLen_d2032
        + impl__FormattedStringPart_53111::<[i8; 5]>::impl__kMaxLen_20c13
        + impl__FormattedStringPart_e418b::<usize>::impl__kMaxLen_c67f7;

    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_8379b(this: *const Self) -> __Cr_array_b7f31<i8, 35> {
        apply_fn_ref_a323(Some(PrintFormattedStringToArray_kFormat_35_18ed_plain), &raw const (*this).parts_)
    }
}

impl FormattedString_usize {
    pub const base_kMaxLen_1ac28: i32 = 1 + impl__FormattedStringPart_e418b::<usize>::impl__kMaxLen_c67f7;

    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_5e898(this: *const Self) -> __Cr_array_b7f31<i8, 21> {
        __Cr_apply_fn_ref_T_1370_ebe09::<usize, 21, impl__FormattedStringPart_e418b<usize>>(
            Some(PrintFormattedStringToArray_kFormat_21_4459_plain),
            &raw const (*this).parts_,
        )
    }
}

pub static FormattedString_usize_kMaxLen_: rt::Const<i32> = rt::Const::new(FormattedString_usize::base_kMaxLen_1ac28);

pub static FormattedString_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_array.p() as *const i8,
        __size_: 0,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i8_array_i32_84de_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_kFormatPart_73e0_array.p() as *const i8,
        __size_: 11,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i8_array_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: impl__JoinedStringViews_kFormatPart_array_dcab9.p() as *const i8,
        __size_: 2,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_i32_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: impl__JoinedStringViews_kFormatPart_array_4ec0a.p() as *const i8,
        __size_: 2,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_u32_i8_array_usize_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: JoinedStringViews_kFormatPart_a137_array.p() as *const i8,
        __size_: 7,
        _of: std::marker::PhantomData,
    });

pub static FormattedString_usize_kFormat: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: impl__JoinedStringViews_kFormatPart_array_a5524.p() as *const i8,
        __size_: 3,
        _of: std::marker::PhantomData,
    });

impl FormattedString_i8_array_i32_i8_array_usize {
    /// Add one more part to the FormattedString. Only allowed on r-value ref (i.e.
    /// temporary object) to avoid misuse like `FormattedString<> str; str << 3;`
    /// instead of `auto str = FormattedString{} << 3;`.
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_0bf37(
        this: *const Self,
        t: *const [i8; 2],
    ) -> FormattedString_i8_array_i32_84de {
        FormattedString_i8_array_i32_84de::new(tuple_cat_3bca(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 2]>>(
                impl__FormattedStringPart_53111::<[i8; 2]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl FormattedString_i8_array_i32_i8_array {
    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> FormattedString_i8_array_i32_i8_array_usize {
        FormattedString_i8_array_i32_i8_array_usize::new(tuple_cat_65bb(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl FormattedString_i8_array_i32 {
    #[inline]
    pub unsafe fn base_op_shl_i8_array_ref_i8_array_ref_const_159_c05bc(
        this: *const Self,
        t: *const [i8; 6],
    ) -> FormattedString_i8_array_i32_i8_array {
        FormattedString_i8_array_i32_i8_array::new(tuple_cat_75b5(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 6]>>(
                impl__FormattedStringPart_53111::<[i8; 6]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_8be71 {
    #[inline]
    pub unsafe fn op_shl_i32(this: *const Self, t: i32) -> FormattedString_i8_array_i32 {
        FormattedString_i8_array_i32::new(tuple_cat_d6ff(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<i32>>(
                impl__FormattedStringPart_e418b::<i32> { value: t },
            ),
        ))
    }
}

impl FormattedString_u32_i8_array {
    #[inline]
    pub unsafe fn op_shl_usize(this: *const Self, t: usize) -> FormattedString_u32_i8_array_usize {
        FormattedString_u32_i8_array_usize::new(tuple_cat_fe19(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_e418b<usize>>(
                impl__FormattedStringPart_e418b::<usize> { value: t },
            ),
        ))
    }
}

impl FormattedString_u32 {
    #[inline]
    pub unsafe fn op_shl_i8_array_ref(this: *const Self, t: *const [i8; 5]) -> FormattedString_u32_i8_array {
        FormattedString_u32_i8_array::new(tuple_cat_ab79(
            &raw const (*this).parts_,
            &mut __Cr_make_tuple_T_1148_7d1d1::<impl__FormattedStringPart_53111<[i8; 5]>>(
                impl__FormattedStringPart_53111::<[i8; 5]> { value: t as *const i8, _of: std::marker::PhantomData },
            ),
        ))
    }
}

impl base_FormattedString_i8_array_93eb6 {
    #[inline(always)]
    pub unsafe fn base_PrintToArray_const_0c62c(this: *const Self) -> __Cr_array_b7f31<i8, 4> {
        __Cr_apply_fn_ref_T_1370_ebe09::<usize, 4, impl__FormattedStringPart_53111<[i8; 4]>>(
            Some(PrintFormattedStringToArray_kFormat_4_2fde_plain),
            &raw const (*this).parts_,
        )
    }
}
