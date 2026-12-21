// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-config.cc

use crate::copies::lib::istream::getline_with_dlm;
use crate::include::libplatform::v8_tracing::TraceConfig;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::sstream::stringstream;
use crate::lib::string::{eq, string};
use rt::{Place as _, Ptr, Text as _};

impl TraceConfig {
    pub unsafe fn create_default_trace_config() -> Ptr<Self> {
        let trace_config = rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new());
        trace_config
            .included_categories
            .push_back(Ptr::to(&mut rt::scoped(string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>))).0));
        trace_config
    }

    pub unsafe fn is_category_group_enabled(&self, category_group: Ptr<i8>) -> bool {
        rt::object!(
            category_stream = stringstream::construct_with_string(
                Ptr::to(&mut rt::scoped(string::with_value(category_group, rt::zeroed!(allocator<i8>))).0),
                ios_base::OUT | ios_base::IN
            )
        );
        while rt::virtual_base::<stringstream, ios>(category_stream, -3).good() {
            rt::scoped!(string, category = string::new());
            getline_with_dlm(category_stream.cast(), category.p(), b',' as i8);
            for included_category in rt::each(self.included_categories.begin().__i, self.included_categories.end().__i)
            {
                if eq(category.p(), included_category) {
                    return true;
                }
            }
        }
        false
    }

    pub unsafe fn add_included_category(&self, included_category: Ptr<i8>) {
        rt::dcheck!(!included_category.is_null() && rt::strlen(included_category) > 0);
        self.included_categories
            .push_back(Ptr::to(&mut rt::scoped(string::with_value(included_category, rt::zeroed!(allocator<i8>))).0));
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/trace_config.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
