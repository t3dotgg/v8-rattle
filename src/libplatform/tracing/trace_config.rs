// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-config.cc

use crate::copies::lib::istream::{getline_with_dlm, istream};
use crate::include::libplatform::v8_tracing::TraceConfig;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::sstream::stringstream;
use crate::lib::string::{eq, string};
use crate::lib::vector::vector;

impl TraceConfig {
    pub unsafe fn create_default_trace_config() -> *mut Self {
        let trace_config = rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
        vector::<string, allocator<string>>::push_back_string_basic_string(
            &raw mut (*trace_config).included_categories,
            &mut rt::scoped(string::with_value(c"v8".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        trace_config
    }

    pub unsafe fn is_category_group_enabled(this: *const Self, category_group: *const i8) -> bool {
        rt::object!(
            category_stream = stringstream::construct_with_string(
                &mut rt::scoped(string::with_value(category_group, rt::zeroed!(allocator<i8>))).0,
                ios_base::OUT | ios_base::IN
            )
        );
        while ios::good(rt::virtual_base_const::<stringstream, ios>(category_stream, -3)) {
            rt::scoped!(string, category = string::new());
            getline_with_dlm(category_stream as *mut istream, &raw mut category, b',' as i8);
            for included_category in rt::each(
                vector::begin(&raw const (*this).included_categories).__i,
                vector::end(&raw const (*this).included_categories).__i,
            ) {
                if eq(&raw const category, included_category) {
                    return true;
                }
            }
        }
        false
    }

    pub unsafe fn add_included_category(this: *mut Self, included_category: *const i8) {
        rt::dcheck!(!included_category.is_null() && rt::strlen(included_category) > 0);
        vector::<string, allocator<string>>::push_back_string_basic_string(
            &raw mut (*this).included_categories,
            &mut rt::scoped(string::with_value(included_category, rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/trace_config.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
