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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::str_cat;
use crate::lib::absl::strings::internal::str_split_internal::{ConvertibleToStringView, Splitter};
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_join::str_join_ptr;
use crate::lib::absl::strings::str_split::str_split;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorStringAllocator;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::io::basename;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputFileComponents {
    /// The identifier that is used to keep track of the crash over time even if
    /// the crash signature or the crashing input changes.
    pub bug_id: basic_string<i8>,
    /// The hash of the crash metadata used to deduplicate crashes.
    pub crash_signature: basic_string<i8>,
    /// The hash of the input.
    pub input_signature: basic_string<i8>,
}

impl InputFileComponents {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).bug_id, &raw mut (*p1).bug_id);
        <basic_string<i8>>::construct_move(&raw mut (*this).crash_signature, &raw mut (*p1).crash_signature);
        <basic_string<i8>>::construct_move(&raw mut (*this).input_signature, &raw mut (*p1).input_signature);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).input_signature);
        <basic_string<i8>>::destroy(&raw mut (*this).crash_signature);
        <basic_string<i8>>::destroy(&raw mut (*this).bug_id);
    }
}

impl ConstructCopy<*mut InputFileComponents, 0, (), (), (), (), (), (), (), (), (), (), 0> for InputFileComponents {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { InputFileComponents::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for InputFileComponents {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InputFileComponents::destroy(this) }
}

impl rt::Destroy for InputFileComponents {
    #[inline(always)]
    unsafe fn destroy(this: *mut InputFileComponents) { InputFileComponents::destroy(this) }
}

/// Returns the components of an input file extracted from the file name.
/// The file name is expected to be in the format
/// `<bug_id>-<crash_signature>-<input_signature>` or `<input_signature>` for
/// backwards compatibility, where `<crash_signature>` and `<input_signature>`
/// don't contain dashes.
pub unsafe fn parse_crashing_input_filename(
    ret: *mut StatusOr<InputFileComponents>,
    input_file_path: basic_string_view<i8, CharTraitsI8>,
) {
    let file_name =
        basename(basic_string_view::<i8, CharTraitsI8>::with_s(input_file_path.data(), input_file_path.size()));
    let mut parts = rt::room!(VectorStringAllocator);
    Splitter::to_string_vector(
        &raw mut parts,
        &str_split(ConvertibleToStringView::from_string_view(file_name), b'-' as i8),
    );
    let _parts = rt::guard(&raw mut parts);
    if VectorStringAllocator::size(&raw const parts) == 1 {
        // Old format where the input file name is both the bug ID and the input
        // signature.
        {
            rt::temp!(t, InputFileComponents);
            let v = t.p();
            <basic_string<i8>>::construct_copy(&raw mut (*v).bug_id, VectorStringAllocator::index(&raw mut parts, 0));
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).crash_signature,
                /* crash_signature= */ rt::EMPTY.as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_copy(
                &raw mut (*v).input_signature,
                VectorStringAllocator::index(&raw mut parts, 0),
            );
            <StatusOr<InputFileComponents>>::construct_from_u_3::<*mut InputFileComponents, InputFileComponents>(
                ret,
                t.live(),
            );
        }
        return;
    }
    if VectorStringAllocator::size(&raw const parts) < 3 {
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_2 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, Status);
            invalid_argument_error(
                t_3.p(),
                {
                    str_cat(
                        t_4.p(),
                        {
                            t = AlphaNum::new(
                                c"Input file name not in the format of <bug_id>-<crash_signature>-<input_signature>: "
                                    .as_ptr(),
                            );
                            &raw const t
                        },
                        {
                            t_2 = AlphaNum::from_string_view(file_name);
                            &raw const t_2
                        },
                    );
                    t_4.live()
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    47,
                    c"../../third_party/fuzztest/src/common/crashing_input_filename.cc".as_ptr(),
                ),
            );
            <StatusOr<InputFileComponents>>::construct_from_status(ret, t_3.live());
        }
        return;
    }
    // bug_id=
    {
        rt::temp!(t, InputFileComponents);
        let v = t.p();
        str_join_ptr(
            &raw mut (*v).bug_id,
            VectorStringAllocator::begin(&raw mut parts),
            VectorStringAllocator::end(&raw mut parts).sub(2),
            basic_string_view::<i8, CharTraitsI8> { __data: c"-".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        <basic_string<i8>>::construct_move(
            &raw mut (*v).crash_signature,
            /* crash_signature= */
            VectorStringAllocator::index(&raw mut parts, VectorStringAllocator::size(&raw const parts).wrapping_sub(2)),
        );
        <basic_string<i8>>::construct_move(
            &raw mut (*v).input_signature,
            /* input_signature= */
            VectorStringAllocator::index(&raw mut parts, VectorStringAllocator::size(&raw const parts).wrapping_sub(1)),
        );
        <StatusOr<InputFileComponents>>::construct_from_u_3::<*mut InputFileComponents, InputFileComponents>(
            ret,
            t.live(),
        );
    }
}
