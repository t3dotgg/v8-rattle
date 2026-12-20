// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-config.cc

use crate::copies::lib::istream::{basic_istream, getline_with_dlm};
use crate::include::libplatform::v8_tracing::TraceConfig;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{basic_string, eq};
use crate::lib::vector::VectorStringAllocator;

impl TraceConfig {
    pub unsafe fn create_default_trace_config() -> *mut Self {
        let trace_config = rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::push_back_move_string_basic_string(
                &raw mut (*trace_config).included_categories,
                t.live(),
            );
        }
        trace_config
    }

    pub unsafe fn is_category_group_enabled(this: *const Self, category_group: *const i8) -> bool {
        rt::local!(category_stream, basic_stringstream);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), category_group, rt::zeroed!(allocator<i8>));
            basic_stringstream::construct_with_s_move(category_stream, t.live(), ios_base::OUT | ios_base::IN);
        }
        let _category_stream = rt::guard(category_stream);
        while basic_ios::good(rt::virtual_base_const::<basic_stringstream, basic_ios>(category_stream, -3)) {
            rt::object!(basic_string<i8>, category = <basic_string<i8>>::construct());
            getline_with_dlm(category_stream as *mut basic_istream, category, b',' as i8);
            for included_category in rt::each(
                VectorStringAllocator::begin_const(&raw const (*this).included_categories).__i,
                VectorStringAllocator::end_const(&raw const (*this).included_categories).__i,
            ) {
                if eq(category, included_category) {
                    return true;
                }
            }
        }
        false
    }

    pub unsafe fn add_included_category(this: *mut Self, included_category: *const i8) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), included_category, rt::zeroed!(allocator<i8>));
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*this).included_categories, t.live());
        }
    }
}
