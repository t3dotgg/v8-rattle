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

use crate::imports::str_cat_with_c;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::strings::str_cat::str_cat_alpha_num;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::io::list_directory;

/// Encapsulates a file-system-based corpus database that contains the coverage,
/// regression, and crashing inputs for each fuzz test in a test binary.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CorpusDatabase {
    pub corpus_path_for_test_binary: string,
    pub use_crashing_inputs: bool,
}

impl CorpusDatabase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).corpus_path_for_test_binary); }

    #[inline]
    pub unsafe fn use_crashing_inputs(this: *const Self) -> bool { (*this).use_crashing_inputs }
}

impl rt::Destroy for CorpusDatabase {
    #[inline(always)]
    unsafe fn destroy(this: *mut CorpusDatabase) { CorpusDatabase::destroy(this) }
}

pub unsafe fn get_inputs(
    ret: *mut vector<string, allocator<string>>,
    corpus_path_for_test_binary: string_view,
    test_name: string_view,
    subdir: string_view,
) {
    if corpus_path_for_test_binary.empty() {
        *ret = vector::<string, allocator<string>>::new();
        return;
    }
    {
        let mut t = rt::room!(AlphaNum);
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        let mut t_5 = rt::room!(AlphaNum);
        rt::temp!(t_6, string);
        str_cat_alpha_num(
            t_6.p(),
            {
                t = AlphaNum::from_string_view(corpus_path_for_test_binary);
                &raw const t
            },
            {
                t_2 = AlphaNum::new(c"/".as_ptr());
                &raw const t_2
            },
            {
                t_3 = AlphaNum::from_string_view(test_name);
                &raw const t_3
            },
            {
                t_4 = AlphaNum::new(c"/".as_ptr());
                &raw const t_4
            },
            {
                t_5 = AlphaNum::from_string_view(subdir);
                &raw const t_5
            },
        );
        list_directory(ret, string::to_string_view(t_6.live()));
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
    pub unsafe fn construct_with_database_path(
        this: *mut Self,
        database_path: string_view,
        binary_identifier: string_view,
        use_crashing_inputs: bool,
    ) {
        CorpusDatabaseClosure::call(
            &raw mut (*this).corpus_path_for_test_binary,
            &CorpusDatabaseClosure { database_path, binary_identifier },
        );
        (*this).use_crashing_inputs = use_crashing_inputs;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CorpusDatabaseClosure {
    pub database_path: string_view,
    pub binary_identifier: string_view,
}

impl CorpusDatabaseClosure {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self) {
        if (*this).database_path.empty() {
            *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        str_cat_with_c(
            ret,
            &AlphaNum::from_string_view((*this).database_path),
            &AlphaNum::new(c"/".as_ptr()),
            &AlphaNum::from_string_view((*this).binary_identifier),
        );
    }
}

impl CorpusDatabase {
    /// Constructs a corpus database directly from `configuration`.
    pub unsafe fn construct(this: *mut Self, configuration: *const Configuration) {
        Self::construct_with_database_path(
            this,
            string::to_string_view(&raw const (*configuration).corpus_database),
            string::to_string_view(&raw const (*configuration).binary_identifier),
            (*configuration).reproduce_findings_as_separate_tests,
        );
    }

    /// Returns set of all regression inputs from `corpus_database` for a fuzz
    /// test.
    pub unsafe fn get_regression_inputs(
        ret: *mut vector<string, allocator<string>>,
        this: *const Self,
        test_name: string_view,
    ) {
        get_inputs(
            ret,
            string::to_string_view(&raw const (*this).corpus_path_for_test_binary),
            test_name,
            string_view::of(c"regression"),
        );
    }

    /// Returns set of all crashing inputs from `corpus_database` for a fuzz test.
    /// Returns an empty set when `use_crashing_inputs` is false.
    pub unsafe fn get_crashing_inputs_if_any(
        ret: *mut vector<string, allocator<string>>,
        this: *const Self,
        test_name: string_view,
    ) {
        if !(*this).use_crashing_inputs {
            *ret = vector::<string, allocator<string>>::new();
            return;
        }
        get_inputs(
            ret,
            string::to_string_view(&raw const (*this).corpus_path_for_test_binary),
            test_name,
            string_view::of(c"crashing"),
        );
    }

    /// Returns set of all corpus inputs from `corpus_database` for a fuzz test.
    pub unsafe fn get_coverage_inputs_if_any(
        ret: *mut vector<string, allocator<string>>,
        this: *const Self,
        test_name: string_view,
    ) {
        get_inputs(
            ret,
            string::to_string_view(&raw const (*this).corpus_path_for_test_binary),
            test_name,
            string_view::of(c"coverage"),
        );
    }
}
