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

use crate::imports::{str_cat_with_c, str_replace_all};
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::PairStringViewBasicStringViewStringView;

/// Returns a Bourne shell string literal to be expanded into `s`
pub unsafe fn shell_escape(ret: *mut basic_string<i8>, s: basic_string_view<i8, CharTraitsI8>) {
    {
        let mut t = rt::room!([PairStringViewBasicStringViewStringView; 1]);
        rt::temp!(t_2, basic_string<i8>);
        str_cat_with_c(
            ret,
            &AlphaNum::new(c"'".as_ptr()),
            &AlphaNum::from_string({
                str_replace_all(
                    t_2.p(),
                    s,
                    initializer_list::<PairStringViewBasicStringViewStringView> {
                        __begin: {
                            t = [PairStringViewBasicStringViewStringView::with_u1_i8_2::<2, 5>(
                                rt::literal(b"'\0"),
                                rt::literal(b"'\\''\0"),
                            )];
                            &raw const t
                        } as *const PairStringViewBasicStringViewStringView,
                        __size: 1,
                    },
                );
                t_2.live()
            }),
            &AlphaNum::new(c"'".as_ptr()),
        );
    }
}
