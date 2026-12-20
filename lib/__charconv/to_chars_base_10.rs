// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/to_chars_base_10.h

use crate::lib::__algorithm::copy_n::copy_n_const_i8_ptr_i32_i8_ptr_0;
use crate::lib::__charconv::tables::{__digits_base_10, __pow10_128, __pow10_128_offset};

#[inline]
pub unsafe fn __itoa___append1_i8_ptr_u32_7d3c2(__first: *mut i8, __value: u32) -> *mut i8 {
    *__first = (b'0' as i8).wrapping_add(__value as i8);
    __first.add(1)
}

#[inline]
pub unsafe fn __itoa___append1_i8_ptr_u32_fba9e(__first: *mut i8, __value: u32) -> *mut i8 {
    *__first = (b'0' as i8).wrapping_add(__value as i8);
    __first.add(1)
}

#[inline]
pub unsafe fn __itoa___append2_i8_ptr_u32_05400(__first: *mut i8, __value: u32) -> *mut i8 {
    copy_n_const_i8_ptr_i32_i8_ptr_0(
        (__digits_base_10.p() as *const i8).offset(__value.wrapping_mul(2) as isize),
        2,
        __first,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append2_i8_ptr_u32_ff1a4(__first: *mut i8, __value: u32) -> *mut i8 {
    crate::src::copies::lib::__algorithm::copy_n::copy_n_const_i8_ptr_i32_i8_ptr_0(
        (__digits_base_10.p() as *const i8).offset(__value.wrapping_mul(2) as isize),
        2,
        __first,
    )
}

#[inline]
pub unsafe fn __itoa___append3_i8_ptr_u32_c45f1(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append2_i8_ptr_u32_05400(__itoa___append1_i8_ptr_u32_7d3c2(__first, __value / 100), __value % 100)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append3_i8_ptr_u32_a95f9(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append2_i8_ptr_u32_ff1a4(__itoa___append1_i8_ptr_u32_fba9e(__first, __value / 100), __value % 100)
}

#[inline]
pub unsafe fn __itoa___append4_i8_ptr_u32_1d458(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append2_i8_ptr_u32_05400(__itoa___append2_i8_ptr_u32_05400(__first, __value / 100), __value % 100)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append4_i8_ptr_u32_96c46(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append2_i8_ptr_u32_ff1a4(__itoa___append2_i8_ptr_u32_ff1a4(__first, __value / 100), __value % 100)
}

#[inline]
pub unsafe fn __itoa___append5_i8_ptr_u32_60faf(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append4_i8_ptr_u32_1d458(__itoa___append1_i8_ptr_u32_7d3c2(__first, __value / 10000), __value % 10000)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append5_i8_ptr_u32_62464(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append4_i8_ptr_u32_96c46(__itoa___append1_i8_ptr_u32_fba9e(__first, __value / 10000), __value % 10000)
}

#[inline]
pub unsafe fn __itoa___append6_i8_ptr_u32_a673d(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append4_i8_ptr_u32_1d458(__itoa___append2_i8_ptr_u32_05400(__first, __value / 10000), __value % 10000)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append6_i8_ptr_u32_2cec2(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append4_i8_ptr_u32_96c46(__itoa___append2_i8_ptr_u32_ff1a4(__first, __value / 10000), __value % 10000)
}

#[inline]
pub unsafe fn __itoa___append7_i8_ptr_u32_63d97(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append6_i8_ptr_u32_a673d(__itoa___append1_i8_ptr_u32_7d3c2(__first, __value / 1000000), __value % 1000000)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append7_i8_ptr_u32_b2f6d(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append6_i8_ptr_u32_2cec2(__itoa___append1_i8_ptr_u32_fba9e(__first, __value / 1000000), __value % 1000000)
}

#[inline]
pub unsafe fn __itoa___append8_i8_ptr_u32_f4749(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append6_i8_ptr_u32_a673d(__itoa___append2_i8_ptr_u32_05400(__first, __value / 1000000), __value % 1000000)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append8_i8_ptr_u32_3324e(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append6_i8_ptr_u32_2cec2(__itoa___append2_i8_ptr_u32_ff1a4(__first, __value / 1000000), __value % 1000000)
}

#[inline]
pub unsafe fn __itoa___append9_i8_ptr_u32_09602(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append8_i8_ptr_u32_f4749(
        __itoa___append1_i8_ptr_u32_7d3c2(__first, __value / 100000000),
        __value % 100000000,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___append9_i8_ptr_u32_4d54f(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append8_i8_ptr_u32_3324e(
        __itoa___append1_i8_ptr_u32_fba9e(__first, __value / 100000000),
        __value % 100000000,
    )
}

#[inline]
pub unsafe fn __append10_u32(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append8_i8_ptr_u32_f4749(
        __itoa___append2_i8_ptr_u32_05400(__first, __value / 100000000),
        __value % 100000000,
    )
}

#[inline]
pub unsafe fn __append10_usize(__first: *mut i8, __value: usize) -> *mut i8 {
    __itoa___append8_i8_ptr_u32_f4749(
        __itoa___append2_i8_ptr_u32_05400(__first, (__value / 100000000) as u32),
        (__value % 100000000) as u32,
    )
}

#[inline]
pub unsafe fn __itoa___base_10_u32_i8_ptr_u32_70881(__first: *mut i8, __value: u32) -> *mut i8 {
    if __value < 1000000 {
        if __value < 10000 {
            if __value < 100 {
                // 0 <= __value < 100
                if __value < 10 {
                    return __itoa___append1_i8_ptr_u32_7d3c2(__first, __value);
                }
                return __itoa___append2_i8_ptr_u32_05400(__first, __value);
            }
            // 100 <= __value < 10'000
            if __value < 1000 {
                return __itoa___append3_i8_ptr_u32_c45f1(__first, __value);
            }
            return __itoa___append4_i8_ptr_u32_1d458(__first, __value);
        }
        // 10'000 <= __value < 1'000'000
        if __value < 100000 {
            return __itoa___append5_i8_ptr_u32_60faf(__first, __value);
        }
        return __itoa___append6_i8_ptr_u32_a673d(__first, __value);
    }
    // __value => 1'000'000
    if __value < 100000000 {
        // 1'000'000 <= __value < 100'000'000
        if __value < 10000000 {
            return __itoa___append7_i8_ptr_u32_63d97(__first, __value);
        }
        return __itoa___append8_i8_ptr_u32_f4749(__first, __value);
    }
    // 100'000'000 <= __value < max
    if __value < 1000000000 {
        return __itoa___append9_i8_ptr_u32_09602(__first, __value);
    }
    __append10_u32(__first, __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___base_10_u32_i8_ptr_u32_e7634(__first: *mut i8, __value: u32) -> *mut i8 {
    if __value < 1000000 {
        if __value < 10000 {
            if __value < 100 {
                // 0 <= __value < 100
                if __value < 10 {
                    return __itoa___append1_i8_ptr_u32_fba9e(__first, __value);
                }
                return __itoa___append2_i8_ptr_u32_ff1a4(__first, __value);
            }
            // 100 <= __value < 10'000
            if __value < 1000 {
                return __itoa___append3_i8_ptr_u32_a95f9(__first, __value);
            }
            return __itoa___append4_i8_ptr_u32_96c46(__first, __value);
        }
        // 10'000 <= __value < 1'000'000
        if __value < 100000 {
            return __itoa___append5_i8_ptr_u32_62464(__first, __value);
        }
        return __itoa___append6_i8_ptr_u32_2cec2(__first, __value);
    }
    // __value => 1'000'000
    if __value < 100000000 {
        // 1'000'000 <= __value < 100'000'000
        if __value < 10000000 {
            return __itoa___append7_i8_ptr_u32_b2f6d(__first, __value);
        }
        return __itoa___append8_i8_ptr_u32_3324e(__first, __value);
    }
    // 100'000'000 <= __value < max
    if __value < 1000000000 {
        return __itoa___append9_i8_ptr_u32_4d54f(__first, __value);
    }
    crate::src::copies::lib::__charconv::to_chars_base_10::__append10_u32(__first, __value)
}

#[inline]
pub unsafe fn __itoa___base_10_u64_i8_ptr_usize_116b1(mut __buffer: *mut i8, mut __value: usize) -> *mut i8 {
    if __value <= 4294967295 {
        return __itoa___base_10_u32_i8_ptr_u32_70881(__buffer, __value as u32);
    }
    // Numbers in the range UINT32_MAX <= val < 10'000'000'000 always contain 10
    // digits and are outputted after this if statement.
    if __value >= 10000000000 {
        // This function properly deterimines the first non-zero leading digit.
        __buffer = __itoa___base_10_u32_i8_ptr_u32_70881(__buffer, (__value / 10000000000) as u32);
        __value = __value % 10000000000;
    }
    __append10_usize(__buffer, __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __itoa___base_10_u64_i8_ptr_usize_a4b29(mut __buffer: *mut i8, mut __value: usize) -> *mut i8 {
    if __value <= 4294967295 {
        return __itoa___base_10_u32_i8_ptr_u32_e7634(__buffer, __value as u32);
    }
    // Numbers in the range UINT32_MAX <= val < 10'000'000'000 always contain 10
    // digits and are outputted after this if statement.
    if __value >= 10000000000 {
        // This function properly deterimines the first non-zero leading digit.
        __buffer = __itoa___base_10_u32_i8_ptr_u32_e7634(__buffer, (__value / 10000000000) as u32);
        __value = __value % 10000000000;
    }
    crate::src::copies::lib::__charconv::to_chars_base_10::__append10_usize(__buffer, __value)
}

#[inline]
pub unsafe fn __pow_10(__exp: i32) -> u128 {
    *(__pow10_128.p() as *const u128).offset(__exp.wrapping_sub(__pow10_128_offset) as isize)
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __base_10_u128(mut __buffer: *mut i8, mut __value: u128) -> *mut i8 {
    // Unlike the 64 to 32 bit case the 128 bit case the "upper half" can't be
    // stored in the "lower half". Instead we first need to handle the top most
    // digits separately.
    //
    // Maximum unsigned values
    // 64  bit                             18'446'744'073'709'551'615 (20 digits)
    // 128 bit    340'282'366'920'938'463'463'374'607'431'768'211'455 (39 digits)
    // step 1     ^                                                   ([0-1] digits)
    // step 2      ^^^^^^^^^^^^^^^^^^^^^^^^^                          ([0-19] digits)
    // step 3                               ^^^^^^^^^^^^^^^^^^^^^^^^^ (19 digits)
    if __value >= __pow_10(38) {
        // step 1
        __buffer = __itoa___append1_i8_ptr_u32_fba9e(__buffer, rt::div(__value, __pow_10(38)) as u32);
        __value = rt::rem(__value, __pow_10(38));
        // step 2 always 19 digits.
        // They are handled here since leading zeros need to be appended to the buffer,
        __buffer = __itoa___append9_i8_ptr_u32_4d54f(__buffer, rt::div(__value, __pow_10(29)) as u32);
        __value = rt::rem(__value, __pow_10(29));
        __buffer = crate::src::copies::lib::__charconv::to_chars_base_10::__append10_usize(
            __buffer,
            rt::div(__value, __pow_10(19)) as usize,
        );
        __value = rt::rem(__value, __pow_10(19));
    } else {
        // step 2
        // This version needs to determine the position of the leading non-zero digit.
        __buffer = __itoa___base_10_u64_i8_ptr_usize_a4b29(__buffer, rt::div(__value, __pow_10(19)) as usize);
        __value = rt::rem(__value, __pow_10(19));
    }
    // Step 3
    __buffer = __itoa___append9_i8_ptr_u32_4d54f(__buffer, (__value / 10000000000) as u32);
    __buffer = crate::src::copies::lib::__charconv::to_chars_base_10::__append10_usize(
        __buffer,
        (__value % 10000000000) as usize,
    );
    __buffer
}
