//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/pad_and_output.h

use crate::lib::__algorithm::copy::{copy_const_i8_ptr_18dc, copy_const_i8_ptr_af35};
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__memory::allocator::allocator;
use crate::lib::ios::ios_base;
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;

pub unsafe fn __Cr___pad_and_output_i8_char_traits_i8_ostreambuf_iterator_i8_i8_ptr_i8_ptr_i8_ptr_ios_0941b(
    mut __s: ostreambuf_iterator_i8,
    __ob: *const i8,
    __op: *const i8,
    __oe: *const i8,
    __iob: *mut ios_base,
    __fl: i8,
) -> ostreambuf_iterator_i8 {
    if __s.__sbuf_.is_null() {
        return __s;
    }
    let sz: isize = rt::ptr_diff(__oe, __ob);
    let mut ns: isize = ios_base::width(__iob);
    if ns > sz {
        ns = ns.wrapping_sub(sz);
    } else {
        ns = 0;
    }
    __s = copy_const_i8_ptr_18dc(__ob, __op, __s);
    if ns > 0 {
        rt::local!(sp, basic_string<i8>);
        rt::ok!(<basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            sp,
            ns as usize,
            __fl,
            rt::zeroed!(allocator<i8>)
        ));
        let _sp = rt::guard(sp);
        if streambuf::sputn(__s.__sbuf_, <basic_string<i8>>::__Cr_data_2ff9e(sp), ns) != ns {
            __s.__sbuf_ = std::ptr::null_mut::<streambuf>();
            return __s;
        }
    }
    __s = copy_const_i8_ptr_18dc(__op, __oe, __s);
    ios_base::width_isize(__iob, 0);
    __s
}

pub unsafe fn __Cr___pad_and_output_i8_char_traits_i8_ostreambuf_iterator_i8_i8_ptr_i8_ptr_i8_ptr_ios_1ca77(
    mut __s: ostreambuf_iterator_i8,
    __ob: *const i8,
    __op: *const i8,
    __oe: *const i8,
    __iob: *mut ios_base,
    __fl: i8,
) -> ostreambuf_iterator_i8 {
    if __s.__sbuf_.is_null() {
        return __s;
    }
    let sz: isize = rt::ptr_diff(__oe, __ob);
    let mut ns = ios_base::width(__iob);
    if ns > sz {
        ns = ns.wrapping_sub(sz);
    } else {
        ns = 0;
    }
    __s = copy_const_i8_ptr_af35(__ob, __op, __s);
    if ns > 0 {
        rt::local!(sp, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(sp, ns as usize, __fl, rt::zeroed!(allocator<i8>));
        let _sp = rt::guard(sp);
        if streambuf::sputn(__s.__sbuf_, <basic_string<i8>>::__Cr_data_2ff9e(sp), ns) != ns {
            __s.__sbuf_ = std::ptr::null_mut::<streambuf>();
            return __s;
        }
    }
    __s = copy_const_i8_ptr_af35(__op, __oe, __s);
    ios_base::width_isize(__iob, 0);
    __s
}
