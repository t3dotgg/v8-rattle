// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-config.cc

use crate::include::libplatform::v8_tracing::TraceConfig;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_string;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::sstream::stringstream;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};

impl TraceConfig {
    pub unsafe fn CreateDefaultTraceConfig() -> *mut Self {
        let trace_config = rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*trace_config).included_categories_, t_2.live());
        }
        trace_config
    }

    pub unsafe fn IsCategoryGroupEnabled(this: *const Self, category_group: *const i8) -> bool {
        rt::local!(category_stream, stringstream);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), category_group, rt::zeroed!(allocator<i8>));
            stringstream::__Cr_ctor_string_ref_u32_119fb(category_stream, t_1.live(), ios_base::out | ios_base::in_);
        }
        let _category_stream = rt::guard(category_stream);
        while ios::good(rt::virtual_base_const::<stringstream, ios>(category_stream, -3)) {
            rt::local!(category, basic_string<i8>);
            <basic_string<i8>>::ctor(category);
            let _category = rt::guard(category);
            getline_i8_char_traits_i8_allocator_i8_i8(category_stream as *mut istream, category, b',' as i8);
            for included_category in rt::each(
                vector_string::begin_const(&raw const (*this).included_categories_).__i_,
                vector_string::end_const(&raw const (*this).included_categories_).__i_,
            ) {
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(category, included_category) {
                    return true;
                }
            }
        }
        false
    }

    pub unsafe fn AddIncludedCategory(this: *mut Self, included_category: *const i8) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), included_category, rt::zeroed!(allocator<i8>));
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).included_categories_, t_1.live());
        }
    }
}
