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

use crate::imports::StrCat;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::{
    ConvertibleToStringView, Splitter_ByChar_AllowEmpty_string_view,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::str_join::StrJoin___wrap_iter_string_ptr;
use crate::lib::third_party::abseil_cpp::absl::strings::str_split::StrSplit_i8;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::io::Basename;

/// Returns the components of an input file extracted from the file name.
/// The file name is expected to be in the format
/// `<bug_id>-<crash_signature>-<input_signature>` or `<input_signature>` for
/// backwards compatibility, where `<crash_signature>` and `<input_signature>`
/// don't contain dashes.
pub unsafe fn ParseCrashingInputFilename(
    ret: *mut StatusOr<InputFileComponents>,
    input_file_path: basic_string_view<i8, char_traits_i8>,
) {
    let file_name =
        Basename(basic_string_view::<i8, char_traits_i8>::new_T(input_file_path.data(), input_file_path.size()));
    let mut parts = rt::room!(vector_string);
    Splitter_ByChar_AllowEmpty_string_view::to_vector_string_vector_string(
        &raw mut parts,
        &StrSplit_i8(ConvertibleToStringView::new_string_view(file_name), b'-' as i8),
    );
    let _parts = rt::guard(&raw mut parts);
    if vector_string::size(&raw const parts) == 1 {
        // Old format where the input file name is both the bug ID and the input
        // signature.
        {
            rt::temp!(t_1, InputFileComponents);
            let v_2 = t_1.p();
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                &raw mut (*v_2).bug_id,
                vector_string::op_index(&raw mut parts, 0),
            );
            <basic_string<i8>>::ctor_0(
                &raw mut (*v_2).crash_signature,
                /* crash_signature= */ rt::EMPTY.as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                &raw mut (*v_2).input_signature,
                vector_string::op_index(&raw mut parts, 0),
            );
            <StatusOr<InputFileComponents>>::ctor_InputFileComponents_0(ret, t_1.live());
        }
        return;
    }
    if vector_string::size(&raw const parts) < 3 {
        {
            let mut t_5 = rt::room!(AlphaNum);
            let mut t_6 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, Status);
            InvalidArgumentError_string_void(
                t_3.p(),
                {
                    StrCat(
                        t_4.p(),
                        {
                            t_5 = AlphaNum::new(
                                c"Input file name not in the format of <bug_id>-<crash_signature>-<input_signature>: "
                                    .as_ptr(),
                            );
                            &raw const t_5
                        },
                        {
                            t_6 = AlphaNum::new_string_view(file_name);
                            &raw const t_6
                        },
                    );
                    t_4.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    47,
                    c"../../third_party/fuzztest/src/common/crashing_input_filename.cc".as_ptr(),
                ),
            );
            <StatusOr<InputFileComponents>>::absl_ctor_Status_ref_374_99855(ret, t_3.live());
        }
        return;
    }
    // bug_id=
    {
        rt::temp!(t_7, InputFileComponents);
        let v_8 = t_7.p();
        StrJoin___wrap_iter_string_ptr(
            &raw mut (*v_8).bug_id,
            vector_string::begin(&raw mut parts),
            vector_string::end(&raw mut parts).__Cr_op_sub_isize_const_d33c5(2),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"-".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*v_8).crash_signature,
            /* crash_signature= */
            vector_string::op_index(&raw mut parts, vector_string::size(&raw const parts).wrapping_sub(2)),
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*v_8).input_signature,
            /* input_signature= */
            vector_string::op_index(&raw mut parts, vector_string::size(&raw const parts).wrapping_sub(1)),
        );
        <StatusOr<InputFileComponents>>::ctor_InputFileComponents_0(ret, t_7.live());
    }
}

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

impl rt::Destroy for InputFileComponents {
    #[inline(always)]
    unsafe fn destroy(this: *mut InputFileComponents) { InputFileComponents::dtor(this) }
}

impl InputFileComponents {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).bug_id, &raw mut (*p1).bug_id);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).crash_signature,
            &raw mut (*p1).crash_signature,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).input_signature,
            &raw mut (*p1).input_signature,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).input_signature);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).crash_signature);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).bug_id);
    }
}
