//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/ordering.h

/// exposition only
pub type _OrdResult = i8;
pub mod _ord_result {
    pub const __less: i8 = -1;
    pub const __equiv: i8 = 0;
    pub const __greater: i8 = 1;
}

pub type _PartialOrdResult = i8;
pub mod _partial_ord_result {
    pub const __less: i8 = -1;
    pub const __equiv: i8 = 0;
    pub const __greater: i8 = 1;
    pub const __unordered: i8 = -127;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _CmpUnspecifiedParam {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct partial_ordering {
    pub __value_: _PartialOrdResult,
}

#[inline]
pub unsafe fn op_eq_partial_ordering(__v: partial_ordering, p2: _CmpUnspecifiedParam) -> bool {
    __v.__value_ == _partial_ord_result::__equiv
}

#[inline]
pub unsafe fn op_lt_partial_ordering(__v: partial_ordering, p2: _CmpUnspecifiedParam) -> bool {
    __v.__value_ == _partial_ord_result::__less
}

impl partial_ordering {
    pub const less: Self = Self { __value_: _partial_ord_result::__less };

    pub const equivalent: Self = Self { __value_: _partial_ord_result::__equiv };

    pub const greater: Self = Self { __value_: _partial_ord_result::__greater };

    pub const unordered: Self = Self { __value_: _partial_ord_result::__unordered };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ordering {
    pub __value_: i8,
}

#[inline]
pub unsafe fn op_eq(__v: weak_ordering, p2: _CmpUnspecifiedParam) -> bool { __v.__value_ == 0 }

#[inline]
pub unsafe fn __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_f3339(
    __v: weak_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ < 0
}

#[inline]
pub unsafe fn __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_0298f(
    __v: weak_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ < 0
}

#[inline]
pub unsafe fn __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_e599c(
    __v: weak_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ > 0
}

#[inline]
pub unsafe fn __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_49874(
    __v: weak_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ > 0
}

impl weak_ordering {
    pub const less: Self = Self { __value_: _ord_result::__less };

    pub const equivalent: Self = Self { __value_: _ord_result::__equiv };

    pub const greater: Self = Self { __value_: _ord_result::__greater };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct strong_ordering {
    pub __value_: i8,
}

impl strong_ordering {
    /// conversions
    #[inline]
    pub unsafe fn to_partial_ordering(self) -> partial_ordering {
        if self.__value_ == 0 {
            partial_ordering::equivalent
        } else if self.__value_ < 0 {
            partial_ordering::less
        } else {
            partial_ordering::greater
        }
    }

    #[inline]
    pub unsafe fn __Cr_to_weak_ordering_const_c8a8d(self) -> weak_ordering {
        if self.__value_ == 0 {
            weak_ordering::equivalent
        } else if self.__value_ < 0 {
            weak_ordering::less
        } else {
            weak_ordering::greater
        }
    }

    #[inline]
    pub unsafe fn __Cr_to_weak_ordering_const_64f6b(self) -> weak_ordering {
        if self.__value_ == 0 {
            weak_ordering::equivalent
        } else if self.__value_ < 0 {
            weak_ordering::less
        } else {
            weak_ordering::greater
        }
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_82742(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ == 0
}

#[inline]
pub unsafe fn __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ == 0
}

#[inline]
pub unsafe fn __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ < 0
}

#[inline]
pub unsafe fn __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ < 0
}

#[inline]
pub unsafe fn __Cr_op_le_strong_ordering__CmpUnspecifiedParam_c58cf(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ <= 0
}

#[inline]
pub unsafe fn __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ <= 0
}

#[inline]
pub unsafe fn __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ > 0
}

#[inline]
pub unsafe fn __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
    __v: strong_ordering,
    p2: _CmpUnspecifiedParam,
) -> bool {
    __v.__value_ > 0
}

#[inline]
pub unsafe fn op_ge_strong_ordering(__v: strong_ordering, p2: _CmpUnspecifiedParam) -> bool { __v.__value_ >= 0 }

#[inline]
pub unsafe fn op_le(p1: _CmpUnspecifiedParam, __v: strong_ordering) -> bool { 0 <= __v.__value_ }

#[inline]
pub unsafe fn op_ge(p1: _CmpUnspecifiedParam, __v: strong_ordering) -> bool { 0 >= __v.__value_ }

#[inline]
pub unsafe fn __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc(
    p1: _CmpUnspecifiedParam,
    __v: strong_ordering,
) -> strong_ordering {
    if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(__v, _CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::greater
    } else if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(__v, _CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::less
    } else {
        __v
    }
}

#[inline]
pub unsafe fn __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_170a7(
    p1: _CmpUnspecifiedParam,
    __v: strong_ordering,
) -> strong_ordering {
    if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(__v, _CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::greater
    } else if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(__v, _CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::less
    } else {
        __v
    }
}

impl strong_ordering {
    pub const less: Self = Self { __value_: _ord_result::__less };

    pub const equal: Self = Self { __value_: _ord_result::__equiv };

    pub const greater: Self = Self { __value_: _ord_result::__greater };
}
