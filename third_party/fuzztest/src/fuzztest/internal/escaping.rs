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

use crate::imports::{str_cat_with_alpha_num, str_replace_all};
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;

/// Returns a Bourne shell string literal to be expanded into `s`
pub unsafe fn shell_escape(ret: *mut string, s: string_view) {
    {
        let mut t = rt::room!([pair<string_view, string_view>; 1]);
        rt::temp!(t_2, string);
        str_cat_with_alpha_num(
            ret,
            &AlphaNum::new(c"'".as_ptr()),
            &AlphaNum::from_string({
                str_replace_all(
                    t_2.p(),
                    s,
                    initializer_list::<pair<string_view, string_view>>::of({
                        t = [pair::<string_view, string_view>::with_u1_i8_array_i8(
                            rt::literal(b"'\0"),
                            rt::literal(b"'\\''\0"),
                        )];
                        &raw const t
                    }),
                );
                t_2.live()
            }),
            &AlphaNum::new(c"'".as_ptr()),
        );
    }
}
