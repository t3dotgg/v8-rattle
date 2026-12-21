// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/name-trait.cc
// What libv8.so has in another form than src/heap/cppgc_internal/name_trait.rs, or alone.

use super::*;
use crate::imports::NO_NAME_DEDUCIBLE;

pub unsafe fn name_trait_base_get_name_from_type_signature_for_cxx(i0: usize) -> [usize; 2] {
    let r = NameTraitBase::get_name_from_type_signature(Ptr::new(i0 as *mut i8));
    rt::c_words::<HeapObjectName, 2>(r)
}

impl NameTraitBase {
    pub unsafe fn get_name_from_type_signature(signature: Ptr<i8>) -> HeapObjectName {
        // Parsing string of structure:
        //    static HeapObjectName NameTrait<int>::GetNameFor(...) [T = int]
        if signature.is_null() {
            return HeapObjectName { value: NO_NAME_DEDUCIBLE.p().cast(), name_was_hidden: false };
        }
        let raw = string_view::from_value(signature);
        let start_pos = raw.rfind_str_2(c"T = ".p(), usize::MAX).wrapping_add(4);
        let len = raw.length().wrapping_sub(start_pos).wrapping_sub(1);
        let name = raw.substr_i8(start_pos, len);
        let name_buffer = rt::operator_new_array(rt::array_size::<i8>(name.length().wrapping_add(1), 0)).cast::<i8>();
        rt::memcpy(name_buffer.cast::<rt::c_void>(), name.data().cast::<rt::c_void>(), name.length());
        *name_buffer.add(name.length()).m() = 0; // ensure null terminator set
        HeapObjectName { value: name_buffer, name_was_hidden: false }
    }
}
