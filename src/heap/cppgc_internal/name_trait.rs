// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/name-trait.cc

use crate::include::cppgc::internal::name_trait::{HeapObjectName, NameTraitBase};
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::name_provider::NO_NAME_DEDUCIBLE;

#[cfg(not(feature = "libv8.so"))]
impl NameTraitBase {
    pub unsafe fn get_name_from_type_signature(signature: Ptr<i8>) -> HeapObjectName {
        // Parsing string of structure:
        //    static HeapObjectName NameTrait<int>::get_name_for(...) [T = int]
        if signature.is_null() {
            return HeapObjectName { value: NO_NAME_DEDUCIBLE.p().cast(), name_was_hidden: false };
        }
        let raw = string_view::from_value(signature);
        let start_pos = raw.rfind_str_2(c"T = ".p(), usize::MAX).wrapping_add(4);
        rt::dcheck!(usize::MAX != start_pos);
        let len = raw.length().wrapping_sub(start_pos).wrapping_sub(1);
        let name = raw.substr_i8(start_pos, len);
        let name_buffer = rt::operator_new_array(rt::array_size::<i8>(name.length().wrapping_add(1), 0)).cast::<i8>();
        rt::memcpy(name_buffer.cast::<rt::c_void>(), name.data().cast::<rt::c_void>(), name.length());
        *name_buffer.add(name.length()).m() = 0; // ensure null terminator set
        HeapObjectName { value: name_buffer, name_was_hidden: false }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/name_trait.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
