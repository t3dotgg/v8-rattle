//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__utility::pair::{pair, pair_const_string_SymbolInfo};
use crate::lib::string::basic_string;
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;

impl pair_const_string_SymbolInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_03500(this: *mut Self) {
        RegexParser_SymbolInfo::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_SymbolInfo_0(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *mut RegexParser_SymbolInfo,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        RegexParser_SymbolInfo::ctor_SymbolInfo_ref(&raw mut (*this).second, __u2);
    }
}

impl rt::Destroy for pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>) {
        pair::<*const rt::c_void, SamplingTestHelper_CodeEventEntry>::__Cr_dtor_40c4f(this)
    }
}

impl pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry> {
    #[inline]
    pub unsafe fn ctor_void_ptr_ref_3668(
        this: *mut Self,
        __u1: *const rt::c_void,
        __u2: *mut SamplingTestHelper_CodeEventEntry,
    ) {
        (*this).first = __u1;
        SamplingTestHelper_CodeEventEntry::local_ctor_CodeEventEntry_ref_d34c7(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_const_void_ptr_CodeEventEntry_0(
        this: *mut Self,
        __p: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) {
        (*this).first = (*__p).first;
        SamplingTestHelper_CodeEventEntry::local_ctor_CodeEventEntry_ref_83366(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
    }
}

#[inline]
pub unsafe fn make_pair_void_ptr_ref_CodeEventEntry_ref(
    ret: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    __t1: *const rt::c_void,
    __t2: *mut SamplingTestHelper_CodeEventEntry,
) {
    pair::<*const rt::c_void, SamplingTestHelper_CodeEventEntry>::ctor_void_ptr_ref_3668(ret, __t1, __t2);
}
