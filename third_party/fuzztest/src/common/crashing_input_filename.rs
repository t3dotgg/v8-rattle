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
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::strings::internal::str_split_internal::ConvertibleToStringView;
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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            bug_id: string::new_move(other.bug_id.p()),
            crash_signature: string::new_move(other.crash_signature.p()),
            input_signature: string::new_move(other.input_signature.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.input_signature.destroy();
        self.crash_signature.destroy();
        self.bug_id.destroy();
    }
}

rt::forward!(InputFileComponents as NewWithZone<Ptr<InputFileComponents>, false, (), (), (), false>: new(other: Ptr<InputFileComponents>) -> Self = Self::new_move);

impl rt::Destroy for InputFileComponents {
    #[inline(always)]
    unsafe fn destroy(this: *mut InputFileComponents) { InputFileComponents::destroy(&*this) }
}

/// Returns the components of an input file extracted from the file name.
/// The file name is expected to be in the format
/// `<bug_id>-<crash_signature>-<input_signature>` or `<input_signature>` for
/// backwards compatibility, where `<crash_signature>` and `<input_signature>`
/// don't contain dashes.
pub unsafe fn parse_crashing_input_filename(ret: Ptr<StatusOr<InputFileComponents>>, input_file_path: string_view) {
    let file_name = basename(string_view::with_value(input_file_path.data(), input_file_path.size()));
    rt::object!(vector<string, allocator<string>>, mut parts = str_split(ConvertibleToStringView::from_string_view(file_name), b'-' as i8).to_string());
    if parts.size() == 1 {
        // Old format where the input file name is both the bug ID and the input
        // signature.
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(InputFileComponents {
                bug_id: string::new_copy(/* bug_id= */ parts.index_mut(0)),
                crash_signature: string::with_value(
                    /* crash_signature= */ Ptr::new(rt::EMPTY.as_ptr()),
                    rt::zeroed!(allocator<i8>),
                ),
                input_signature: string::new_copy(/* input_signature= */ parts.index_mut(0)),
            })
            .0,
        ));
        return;
    }
    if parts.size() < 3 {
        {
            let mut t = AlphaNum::new(
                c"Input file name not in the format of <bug_id>-<crash_signature>-<input_signature>: ".p(),
            );
            let mut t_3 = AlphaNum::from_string_view(file_name);
            rt::temp!(t_2, string);
            str_cat(t_2.p().raw(), t.p().raw(), t_3.p().raw());
            rt::object!(
                Status,
                t_4 = invalid_argument_error(
                    t_2.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        47,
                        c"../../third_party/fuzztest/src/common/crashing_input_filename.cc".p()
                    )
                )
            );
            ret.construct_from_status(t_4);
        }
        return;
    }
    // bug_id=
    rt::temp!(t, InputFileComponents);
    ret.construct_from_value({
        let v = t.p();
        str_join_ptr(v.bug_id.p(), parts.begin_mut(), parts.end_mut().sub(2), string_view::of(c"-"));
        v.m().crash_signature =
            string::new_move(/* crash_signature= */ parts.index_mut(parts.size().wrapping_sub(2)));
        v.m().input_signature =
            string::new_move(/* input_signature= */ parts.index_mut(parts.size().wrapping_sub(1)));
        t.live()
    });
}
