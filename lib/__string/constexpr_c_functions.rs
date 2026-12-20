//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::lib::__utility::element_count::__element_count;

#[inline]
pub unsafe fn __constexpr_strlen(__str: *const i8) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str)
}

/// Because of __is_trivially_equality_comparable_v we know that comparing the object representations is equivalent
/// to a std::memcmp(...) == 0. Since we have multiple objects contiguously in memory, we can call memcmp once instead
/// of invoking it on every object individually.
#[inline]
pub unsafe fn __Cr___constexpr_memcmp_equal_T_T___element_count_103_d2e51<_Tp: Copy>(
    __lhs: *const _Tp,
    __rhs: *const _Tp,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count * size_of::<_Tp>()) == 0
}

#[inline]
pub unsafe fn __Cr___constexpr_memcmp_equal_T_T___element_count_103_e11c7<_Tp: Copy>(
    __lhs: *const _Tp,
    __rhs: *const _Tp,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<_Tp>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memchr_i8_ptr(__str: *const i8, __value: i8, __count: usize) -> *const i8 {
    let value_buffer: i8 = (&raw const __value).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const i8
}

#[inline]
pub unsafe fn __constexpr_memchr<_Tp: Copy>(__str: *const _Tp, mut __value: _Tp, __count: usize) -> *const _Tp {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const _Tp
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_T_T___element_count_207_60101<_Tp: Copy>(
    __dest: *mut _Tp,
    __src: *const _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<_Tp>()));
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_T_T___element_count_207_d54c1<_Tp: Copy>(
    __dest: *mut _Tp,
    __src: *mut _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<_Tp>()));
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_T_T___element_count_207_c4d19<_Tp: Copy>(
    __dest: *mut _Tp,
    __src: *mut _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count * size_of::<_Tp>());
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_T_T___element_count_207_c0f4d<_Tp: Copy>(
    __dest: *mut _Tp,
    __src: *const _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count * size_of::<_Tp>());
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_T_T___element_count_207_c1d37<_Tp: Copy, const N: usize>(
    __dest: *mut _Tp,
    __src: *const _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            (count - 1).wrapping_mul(size_of::<_Tp>()).wrapping_add(N),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_T_T___element_count_207_01237<_Tp: Copy, const N: usize>(
    __dest: *mut _Tp,
    __src: *mut _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            (count - 1).wrapping_mul(size_of::<_Tp>()).wrapping_add(N),
        );
    }
    __dest
}
