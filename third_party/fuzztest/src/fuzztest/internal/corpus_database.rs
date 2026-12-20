// Copyright 2023 Google LLC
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
// From third_party/fuzztest/src/fuzztest/internal/corpus_database.cc, third_party/fuzztest/src/fuzztest/internal/corpus_database.h

use crate::imports::StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_cat::StrCat;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::io::ListDirectory;

pub unsafe fn GetInputs(
    ret: *mut vector_string,
    corpus_path_for_test_binary: basic_string_view<i8, char_traits_i8>,
    test_name: basic_string_view<i8, char_traits_i8>,
    subdir: basic_string_view<i8, char_traits_i8>,
) {
    if corpus_path_for_test_binary.empty() {
        *ret = vector_string::new();
        return;
    }
    {
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        let mut t_5 = rt::room!(AlphaNum);
        let mut t_6 = rt::room!(AlphaNum);
        rt::temp!(t_1, basic_string<i8>);
        StrCat(
            t_1.p(),
            {
                t_2 = AlphaNum::new_string_view(corpus_path_for_test_binary);
                &raw const t_2
            },
            {
                t_3 = AlphaNum::new(c"/".as_ptr());
                &raw const t_3
            },
            {
                t_4 = AlphaNum::new_string_view(test_name);
                &raw const t_4
            },
            {
                t_5 = AlphaNum::new(c"/".as_ptr());
                &raw const t_5
            },
            {
                t_6 = AlphaNum::new_string_view(subdir);
                &raw const t_6
            },
        );
        ListDirectory(ret, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

impl CorpusDatabase {
    /// Constructs a corpus database for `binary_identifier` located at
    /// `database_path`. `database_path` can be absolute or relative to the path
    /// given by the environment variable TEST_SRCDIR, and `binary_identifier` is
    /// the test binary's relative path within `database_path`.
    ///
    /// The parameter `use_crashing_inputs` controls whether the database gives
    /// access to or ignores the crashing inputs.
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        database_path: basic_string_view<i8, char_traits_i8>,
        binary_identifier: basic_string_view<i8, char_traits_i8>,
        use_crashing_inputs: bool,
    ) {
        CorpusDatabase_ctor_Lambda::call(
            &raw mut (*this).corpus_path_for_test_binary_,
            &CorpusDatabase_ctor_Lambda { database_path, binary_identifier },
        );
        (*this).use_crashing_inputs_ = use_crashing_inputs;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CorpusDatabase_ctor_Lambda {
    pub database_path: basic_string_view<i8, char_traits_i8>,
    pub binary_identifier: basic_string_view<i8, char_traits_i8>,
}

impl CorpusDatabase_ctor_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).database_path.empty() {
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            ret,
            &AlphaNum::new_string_view((*this).database_path),
            &AlphaNum::new(c"/".as_ptr()),
            &AlphaNum::new_string_view((*this).binary_identifier),
        );
    }
}

impl CorpusDatabase {
    /// Constructs a corpus database directly from `configuration`.
    pub unsafe fn ctor(this: *mut Self, configuration: *const Configuration) {
        Self::ctor_string_view(
            this,
            <basic_string<i8>>::to_string_view(&raw const (*configuration).corpus_database),
            <basic_string<i8>>::to_string_view(&raw const (*configuration).binary_identifier),
            (*configuration).reproduce_findings_as_separate_tests,
        );
    }

    /// Returns set of all regression inputs from `corpus_database` for a fuzz
    /// test.
    pub unsafe fn GetRegressionInputs(
        ret: *mut vector_string,
        this: *const Self,
        test_name: basic_string_view<i8, char_traits_i8>,
    ) {
        GetInputs(
            ret,
            <basic_string<i8>>::to_string_view(&raw const (*this).corpus_path_for_test_binary_),
            test_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"regression".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        );
    }

    /// Returns set of all crashing inputs from `corpus_database` for a fuzz test.
    /// Returns an empty set when `use_crashing_inputs_` is false.
    pub unsafe fn GetCrashingInputsIfAny(
        ret: *mut vector_string,
        this: *const Self,
        test_name: basic_string_view<i8, char_traits_i8>,
    ) {
        if !(*this).use_crashing_inputs_ {
            *ret = vector_string::new();
            return;
        }
        GetInputs(
            ret,
            <basic_string<i8>>::to_string_view(&raw const (*this).corpus_path_for_test_binary_),
            test_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"crashing".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        );
    }

    /// Returns set of all corpus inputs from `corpus_database` for a fuzz test.
    pub unsafe fn GetCoverageInputsIfAny(
        ret: *mut vector_string,
        this: *const Self,
        test_name: basic_string_view<i8, char_traits_i8>,
    ) {
        GetInputs(
            ret,
            <basic_string<i8>>::to_string_view(&raw const (*this).corpus_path_for_test_binary_),
            test_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"coverage".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        );
    }
}

/// Encapsulates a file-system-based corpus database that contains the coverage,
/// regression, and crashing inputs for each fuzz test in a test binary.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CorpusDatabase {
    pub corpus_path_for_test_binary_: basic_string<i8>,
    pub use_crashing_inputs_: bool,
}

impl rt::Destroy for CorpusDatabase {
    #[inline(always)]
    unsafe fn destroy(this: *mut CorpusDatabase) { CorpusDatabase::dtor(this) }
}

impl CorpusDatabase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).corpus_path_for_test_binary_);
    }

    #[inline]
    pub unsafe fn use_crashing_inputs(this: *const Self) -> bool { (*this).use_crashing_inputs_ }
}
