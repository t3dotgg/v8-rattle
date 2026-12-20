//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/put_character_sequence.h

use crate::imports::__set_badbit_and_consider_rethrow;
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__locale_dir::pad_and_output::{
    __Cr___pad_and_output_i8_char_traits_i8_ostreambuf_iterator_i8_i8_ptr_i8_ptr_i8_ptr_ios_0941b,
    __Cr___pad_and_output_i8_char_traits_i8_ostreambuf_iterator_i8_i8_ptr_i8_ptr_i8_ptr_ios_1ca77,
};
use crate::lib::__ostream::basic_ostream::{ostream, ostream_sentry};
use crate::lib::ios::{ios, ios_base};

pub unsafe fn __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b(
    __os: *mut ostream,
    __str: *const i8,
    __len: usize,
) -> *mut ostream {
    'tried: {
        'caught: {
            rt::tried!();
            {
                let mut s = ostream_sentry::new(__os);
                let ___s = rt::guard(&raw mut s);
                if ostream_sentry::to_bool(&raw const s) {
                    if rt::ok!(
                        __Cr___pad_and_output_i8_char_traits_i8_ostreambuf_iterator_i8_i8_ptr_i8_ptr_i8_ptr_ios_0941b(
                            ostreambuf_iterator_i8::__Cr_new_ostream_ref_13bf8(__os),
                            __str,
                            if (ios_base::flags_const(rt::virtual_base_const::<ostream, ios_base>(__os, -3))
                                & ios_base::adjustfield)
                                == ios_base::left
                            {
                                __str.add(__len)
                            } else {
                                __str
                            },
                            __str.add(__len),
                            rt::virtual_base::<ostream, ios_base>(__os, -3),
                            ios::fill_const(rt::virtual_base_const::<ostream, ios>(__os, -3))
                        ),
                        break 'caught
                    )
                    .__Cr_failed_const_ac658()
                    {
                        ios::setstate(rt::virtual_base::<ostream, ios>(__os, -3), ios_base::badbit | ios_base::failbit);
                    }
                }
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught_any() {
            __set_badbit_and_consider_rethrow(rt::virtual_base::<ostream, ios_base>(__os, -3));
        }
    }
    __os
}

pub unsafe fn __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99(
    __os: *mut ostream,
    __str: *const i8,
    __len: usize,
) -> *mut ostream {
    let mut s = ostream_sentry::new(__os);
    let ___s = rt::guard(&raw mut s);
    if ostream_sentry::to_bool(&raw const s) {
        if __Cr___pad_and_output_i8_char_traits_i8_ostreambuf_iterator_i8_i8_ptr_i8_ptr_i8_ptr_ios_1ca77(
            ostreambuf_iterator_i8::__Cr_new_ostream_ref_ad9a7(__os),
            __str,
            if (ios_base::flags_const(rt::virtual_base_const::<ostream, ios_base>(__os, -3)) & ios_base::adjustfield)
                == ios_base::left
            {
                __str.add(__len)
            } else {
                __str
            },
            __str.add(__len),
            rt::virtual_base::<ostream, ios_base>(__os, -3),
            ios::fill_const(rt::virtual_base_const::<ostream, ios>(__os, -3)),
        )
        .__Cr_failed_const_2c0d6()
        {
            ios::setstate(rt::virtual_base::<ostream, ios>(__os, -3), ios_base::badbit | ios_base::failbit);
        }
    }
    __os
}
