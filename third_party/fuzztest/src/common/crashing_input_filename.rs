// Copyright 2025 The Centipede Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/common/crashing_input_filename.cc, third_party/fuzztest/src/common/crashing_input_filename.h

use crate::imports::str_cat;
use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::lib::absl::strings::internal::str_split_internal::{ConvertToContainerString, ConvertibleToStringView, Splitter};
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_join::str_join_ptr;
use crate::lib::absl::strings::str_split::str_split;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::io::basename;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputFileComponents {
    /// The identifier that is used to keep track of the crash over time even if
    /// the crash signature or the crashing input changes.
    pub bug_id: string,
    /// The hash of the crash metadata used to deduplicate crashes.
    pub crash_signature: string,
    /// The hash of the input.
    pub input_signature: string,
}

impl InputFileComponents {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            bug_id: string::new_move(&raw mut (*other).bug_id),
            crash_signature: string::new_move(&raw mut (*other).crash_signature),
            input_signature: string::new_move(&raw mut (*other).input_signature),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).input_signature);
        string::destroy(&raw mut (*this).crash_signature);
        string::destroy(&raw mut (*this).bug_id);
    }
}

rt::forward!(InputFileComponents as NewWithZone<*mut InputFileComponents, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(InputFileComponents as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl rt::Destroy for InputFileComponents {
    #[inline(always)]
    unsafe fn destroy(this: *mut InputFileComponents) { InputFileComponents::destroy(this) }
}

/// Returns the components of an input file extracted from the file name.
/// The file name is expected to be in the format
/// `<bug_id>-<crash_signature>-<input_signature>` or `<input_signature>` for
/// backwards compatibility, where `<crash_signature>` and `<input_signature>`
/// don't contain dashes.
pub unsafe fn parse_crashing_input_filename(ret: *mut StatusOr<InputFileComponents>, input_file_path: string_view) {
    let file_name = basename(string_view::with_value(input_file_path.data(), input_file_path.size()));
    let mut parts = rt::room!(vector<string, allocator<string>>);
    Splitter::to_value::<_, ConvertToContainerString>(
        &raw mut parts,
        &str_split(ConvertibleToStringView::from_string_view(file_name), b'-' as i8),
    );
    let _parts = rt::guard(&raw mut parts);
    if vector::<string, allocator<string>>::size_string(&raw const parts) == 1 {
        // Old format where the input file name is both the bug ID and the input
        // signature.
        StatusOr::construct_from_value(
            ret,
            &mut rt::scoped(InputFileComponents {
                bug_id: string::new_copy(vector::<string, allocator<string>>::index_mut_string(&raw mut parts, 0)),
                crash_signature: string::with_value(
                    /* crash_signature= */ rt::EMPTY.as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ),
                input_signature: string::new_copy(vector::<string, allocator<string>>::index_mut_string(
                    &raw mut parts,
                    0,
                )),
            })
            .0,
        );
        return;
    }
    if vector::<string, allocator<string>>::size_string(&raw const parts) < 3 {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            rt::temp!(t_4, Status);
            invalid_argument_error(
                t_4.p(),
                {
                    str_cat(
                        t_2.p(),
                        {
                            t = AlphaNum::new(
                                c"Input file name not in the format of <bug_id>-<crash_signature>-<input_signature>: "
                                    .as_ptr(),
                            );
                            &raw const t
                        },
                        {
                            t_3 = AlphaNum::from_string_view(file_name);
                            &raw const t_3
                        },
                    );
                    t_2.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    47,
                    c"../../third_party/fuzztest/src/common/crashing_input_filename.cc".as_ptr(),
                ),
            );
            StatusOr::construct_from_status(ret, t_4.live());
        }
        return;
    }
    // bug_id=
    {
        rt::temp!(t, InputFileComponents);
        let v = t.p();
        str_join_ptr(
            &raw mut (*v).bug_id,
            vector::begin_mut(&raw mut parts),
            vector::end_mut(&raw mut parts).sub(2),
            string_view::of(c"-"),
        );
        (*v).crash_signature =
            string::new_move(/* crash_signature= */ vector::<string, allocator<string>>::index_mut_string(
                &raw mut parts,
                vector::<string, allocator<string>>::size_string(&raw const parts).wrapping_sub(2),
            ));
        (*v).input_signature =
            string::new_move(/* input_signature= */ vector::<string, allocator<string>>::index_mut_string(
                &raw mut parts,
                vector::<string, allocator<string>>::size_string(&raw const parts).wrapping_sub(1),
            ));
        StatusOr::construct_from_value(ret, t.live());
    }
}
