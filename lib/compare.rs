// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/compare_three_way.h, third_party/libc++/src/include/__compare/ordering.h, third_party/libc++/src/include/__compare/synth_three_way.h

#[cfg(feature = "v8")]
use crate::include::v8_script::ScriptType;
#[cfg(feature = "v8")]
use crate::src::d8::d8::ModuleType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compare_three_way {
    pub _empty: u8,
}

impl compare_three_way {
    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: *mut T, __u: *mut T) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }
}

/// exposition only
pub type OrdResult = i8;
pub mod ord_result {
    pub const LESS: i8 = -1;
    pub const EQUIV: i8 = 0;
    pub const GREATER: i8 = 1;
}

pub type PartialOrdResult = i8;
pub mod partial_ord_result {
    pub const LESS: i8 = -1;
    pub const EQUIV: i8 = 0;
    pub const GREATER: i8 = 1;
    pub const UNORDERED: i8 = -127;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpUnspecifiedParam {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct partial_ordering {
    pub __value: PartialOrdResult,
}

#[inline]
pub unsafe fn eq(__v: partial_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value == partial_ord_result::EQUIV }

#[inline]
pub unsafe fn lt(__v: partial_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value == partial_ord_result::LESS }

impl partial_ordering {
    pub const LESS: Self = Self { __value: partial_ord_result::LESS };

    pub const EQUIVALENT: Self = Self { __value: partial_ord_result::EQUIV };

    pub const GREATER: Self = Self { __value: partial_ord_result::GREATER };

    pub const UNORDERED: Self = Self { __value: partial_ord_result::UNORDERED };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ordering {
    pub __value: i8,
}

#[inline]
pub unsafe fn eq_weak_ordering(__v: weak_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value == 0 }

#[inline]
pub unsafe fn lt_weak_ordering(__v: weak_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value < 0 }

#[inline]
pub unsafe fn lt_weak_ordering_2(__v: weak_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value < 0 }

#[inline]
pub unsafe fn gt(__v: weak_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value > 0 }

#[inline]
pub unsafe fn gt_2(__v: weak_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value > 0 }

pub trait Lt: Sized {
    unsafe fn lt(__v: Self, p2: CmpUnspecifiedParam) -> bool;
}

impl Lt for weak_ordering {
    #[inline(always)]
    unsafe fn lt(__v: Self, p2: CmpUnspecifiedParam) -> bool { lt_weak_ordering_2(__v, p2) }
}

pub trait Gt: Sized {
    unsafe fn gt(__v: Self, p2: CmpUnspecifiedParam) -> bool;
}

impl Gt for weak_ordering {
    #[inline(always)]
    unsafe fn gt(__v: Self, p2: CmpUnspecifiedParam) -> bool { gt_2(__v, p2) }
}

impl weak_ordering {
    pub const LESS: Self = Self { __value: ord_result::LESS };

    pub const EQUIVALENT: Self = Self { __value: ord_result::EQUIV };

    pub const GREATER: Self = Self { __value: ord_result::GREATER };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct strong_ordering {
    pub __value: i8,
}

impl strong_ordering {
    /// conversions
    #[inline]
    pub unsafe fn to_partial_ordering(self) -> partial_ordering {
        if self.__value == 0 {
            partial_ordering::EQUIVALENT
        } else if self.__value < 0 {
            partial_ordering::LESS
        } else {
            partial_ordering::GREATER
        }
    }

    #[inline]
    pub unsafe fn to_weak_ordering(self) -> weak_ordering {
        if self.__value == 0 {
            weak_ordering::EQUIVALENT
        } else if self.__value < 0 {
            weak_ordering::LESS
        } else {
            weak_ordering::GREATER
        }
    }

    #[inline]
    pub unsafe fn to_weak_ordering_2(self) -> weak_ordering {
        if self.__value == 0 {
            weak_ordering::EQUIVALENT
        } else if self.__value < 0 {
            weak_ordering::LESS
        } else {
            weak_ordering::GREATER
        }
    }
}

#[inline]
pub unsafe fn eq_strong_ordering(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value == 0 }

#[inline]
pub unsafe fn eq_strong_ordering_2(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value == 0 }

#[inline]
pub unsafe fn lt_strong_ordering(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value < 0 }

#[inline]
pub unsafe fn lt_strong_ordering_2(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value < 0 }

#[inline]
pub unsafe fn le(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value <= 0 }

#[inline]
pub unsafe fn le_2(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value <= 0 }

#[inline]
pub unsafe fn gt_strong_ordering(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value > 0 }

#[inline]
pub unsafe fn gt_strong_ordering_2(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value > 0 }

#[inline]
pub unsafe fn ge(__v: strong_ordering, p2: CmpUnspecifiedParam) -> bool { __v.__value >= 0 }

#[inline]
pub unsafe fn le_cmp_unspecified_param(p1: CmpUnspecifiedParam, __v: strong_ordering) -> bool { 0 <= __v.__value }

#[inline]
pub unsafe fn ge_cmp_unspecified_param(p1: CmpUnspecifiedParam, __v: strong_ordering) -> bool { 0 >= __v.__value }

#[inline]
pub unsafe fn cmp(p1: CmpUnspecifiedParam, __v: strong_ordering) -> strong_ordering {
    if lt_strong_ordering(__v, CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::GREATER
    } else if gt_strong_ordering(__v, CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::LESS
    } else {
        __v
    }
}

#[inline]
pub unsafe fn cmp_2(p1: CmpUnspecifiedParam, __v: strong_ordering) -> strong_ordering {
    if lt_strong_ordering_2(__v, CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::GREATER
    } else if gt_strong_ordering_2(__v, CmpUnspecifiedParam { _empty: 0 }) {
        strong_ordering::LESS
    } else {
        __v
    }
}

impl Lt for strong_ordering {
    #[inline(always)]
    unsafe fn lt(__v: Self, p2: CmpUnspecifiedParam) -> bool { lt_strong_ordering_2(__v, p2) }
}

impl Gt for strong_ordering {
    #[inline(always)]
    unsafe fn gt(__v: Self, p2: CmpUnspecifiedParam) -> bool { gt_strong_ordering_2(__v, p2) }
}

impl strong_ordering {
    pub const LESS: Self = Self { __value: ord_result::LESS };

    pub const EQUAL: Self = Self { __value: ord_result::EQUIV };

    pub const GREATER: Self = Self { __value: ord_result::GREATER };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

pub trait Call<_Tp>: Sized {
    unsafe fn call(this: *const Closure, __t: _Tp, __u: _Tp) -> strong_ordering;
}

impl Closure {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, __t: *mut T, __u: *mut T) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }
}

// [expos.only.func]

pub const SYNTH_THREE_WAY: Closure = Closure { _empty: 0 };

pub static SYNTH_THREE_WAY_STATIC: rt::Const<Closure> = rt::Const::new(SYNTH_THREE_WAY);

#[cfg(feature = "v8")]
impl Call<i32> for Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __t: i32, __u: i32) -> strong_ordering { Closure::call_i32(this, __t, __u) }
}

#[cfg(feature = "v8")]
impl Call<isize> for Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __t: isize, __u: isize) -> strong_ordering { Closure::call_isize(this, __t, __u) }
}

#[cfg(feature = "v8")]
impl Call<usize> for Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __t: usize, __u: usize) -> strong_ordering { Closure::call_usize(this, __t, __u) }
}

impl<T: Copy> Call<*mut T> for Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __t: *mut T, __u: *mut T) -> strong_ordering {
        Closure::call::<T>(this, __t, __u)
    }
}

#[cfg(feature = "shell")]
impl Call<ModuleType> for Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __t: ModuleType, __u: ModuleType) -> strong_ordering {
        Closure::call_module_type(this, __t, __u)
    }
}

#[cfg(feature = "shell")]
impl Call<ScriptType> for Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __t: ScriptType, __u: ScriptType) -> strong_ordering {
        Closure::call_script_type(this, __t, __u)
    }
}
