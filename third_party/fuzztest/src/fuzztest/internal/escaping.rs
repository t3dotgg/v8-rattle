// Copyright 2025 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/escaping.cc

use crate::imports::{StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, StrReplaceAll};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_string_view_string_view;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;

/// Returns a Bourne shell string literal to be expanded into `s`
pub unsafe fn ShellEscape(ret: *mut basic_string<i8>, s: basic_string_view<i8, char_traits_i8>) {
    {
        let mut t_2 = rt::room!([pair_string_view_string_view; 1]);
        rt::temp!(t_1, basic_string<i8>);
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            ret,
            &AlphaNum::new(c"'".as_ptr()),
            &AlphaNum::new_allocator_i8({
                StrReplaceAll(
                    t_1.p(),
                    s,
                    initializer_list::<pair_string_view_string_view> {
                        __begin_: {
                            t_2 = [pair_string_view_string_view::new_i8_array_ref_i8_array_ref_155::<2, 5>(
                                c"'".as_ptr() as *const [i8; 2],
                                c"'\\''".as_ptr() as *const [i8; 5],
                            )];
                            &raw const t_2
                        } as *const pair_string_view_string_view,
                        __size_: 1,
                    },
                );
                t_1.live()
            }),
            &AlphaNum::new(c"'".as_ptr()),
        );
    }
}
