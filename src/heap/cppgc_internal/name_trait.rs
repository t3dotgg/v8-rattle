// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/name-trait.cc

use crate::include::cppgc::internal::name_trait::{HeapObjectName, NameTraitBase};
use crate::include::cppgc::name_provider::NameProvider_kNoNameDeducible;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

impl NameTraitBase {
    // static
    pub unsafe fn GetNameFromTypeSignature(signature: *const i8) -> HeapObjectName {
        // Parsing string of structure:
        //    static HeapObjectName NameTrait<int>::GetNameFor(...) [T = int]
        if signature.is_null() {
            return HeapObjectName { value: NameProvider_kNoNameDeducible.p() as *const i8, name_was_hidden: false };
        }
        let raw = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(signature);
        let start_pos = raw.__Cr_rfind_i8_ptr_usize_const_7158e(c"T = ".as_ptr(), usize::MAX).wrapping_add(4);
        let len = raw.length().wrapping_sub(start_pos).wrapping_sub(1);
        let name = raw.__Cr_substr_usize_usize_const_620df(start_pos, len);
        let n_1 = name.length().wrapping_add(1);
        let name_buffer = rt::operator_new(rt::array_size::<i8>(n_1, 0)) as *mut i8;
        rt::memcpy(name_buffer as *mut rt::c_void, name.data() as *const rt::c_void, name.length());
        *name_buffer.add(name.length()) = 0;
        HeapObjectName { value: name_buffer, name_was_hidden: false }
    }
}
