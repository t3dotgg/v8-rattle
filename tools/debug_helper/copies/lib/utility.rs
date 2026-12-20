//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::string::basic_string;
use crate::lib::utility::PairStringBasicStringObjectProperty;
use crate::lib::vector::VectorObjectPropertyUniquePtrAllocator;

impl PairStringBasicStringObjectProperty {
    #[inline]
    pub unsafe fn destroy_object_property(this: *mut Self) {
        VectorObjectPropertyUniquePtrAllocator::destroy_12(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }
}

impl rt::Destroy for PairStringBasicStringObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringObjectProperty) {
        PairStringBasicStringObjectProperty::destroy_object_property(this)
    }
}
