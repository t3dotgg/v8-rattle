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

use crate::imports::str_cat_with_alpha_num;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::strings::str_cat::str_cat_alpha_num;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::io::list_directory;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) { self.corpus_path_for_test_binary.destroy(); }

    #[inline]
    pub unsafe fn use_crashing_inputs(&self) -> bool { self.use_crashing_inputs }
}

impl rt::Destroy for CorpusDatabase {
    #[inline(always)]
    unsafe fn destroy(this: *mut CorpusDatabase) { CorpusDatabase::destroy(&*this) }
}

pub unsafe fn get_inputs(
    ret: Ptr<vector<string, allocator<string>>>,
    corpus_path_for_test_binary: string_view,
    test_name: string_view,
    subdir: string_view,
) {
    if corpus_path_for_test_binary.empty() {
        *ret.m() = vector::new();
        return;
    }
    let mut t = AlphaNum::from_string_view(corpus_path_for_test_binary);
    let mut t_2 = AlphaNum::new(c"/".p());
    let mut t_3 = AlphaNum::from_string_view(test_name);
    let mut t_4 = AlphaNum::new(c"/".p());
    let mut t_5 = AlphaNum::from_string_view(subdir);
    rt::object!(string, t_6 = str_cat_alpha_num(t.p(), t_2.p(), t_3.p(), t_4.p(), t_5.p()));
    list_directory(ret, t_6.to_basic_string_view());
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
        &self,
        database_path: string_view,
        binary_identifier: string_view,
        use_crashing_inputs: bool,
    ) {
        CorpusDatabaseClosure { database_path, binary_identifier }.call(self.corpus_path_for_test_binary.p());
        self.m().use_crashing_inputs = use_crashing_inputs;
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
    pub unsafe fn call(&self, ret: Ptr<string>) {
        if self.database_path.empty() {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        str_cat_with_alpha_num(
            ret.raw(),
            Ptr::to(&mut AlphaNum::from_string_view(self.database_path)).raw(),
            Ptr::to(&mut AlphaNum::new(c"/".p())).raw(),
            Ptr::to(&mut AlphaNum::from_string_view(self.binary_identifier)).raw(),
        );
    }
}

impl CorpusDatabase {
    /// Constructs a corpus database directly from `configuration`.
    pub unsafe fn construct(&self, configuration: Ptr<Configuration>) {
        self.construct_with_database_path(
            configuration.corpus_database.to_basic_string_view(),
            configuration.binary_identifier.to_basic_string_view(),
            configuration.reproduce_findings_as_separate_tests,
        );
    }

    /// Returns set of all regression inputs from `corpus_database` for a fuzz
    /// test.
    pub unsafe fn get_regression_inputs(&self, ret: Ptr<vector<string, allocator<string>>>, test_name: string_view) {
        get_inputs(
            ret,
            self.corpus_path_for_test_binary.to_basic_string_view(),
            test_name,
            string_view::of(c"regression"),
        );
    }

    /// Returns set of all crashing inputs from `corpus_database` for a fuzz test.
    /// Returns an empty set when `use_crashing_inputs` is false.
    pub unsafe fn get_crashing_inputs_if_any(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        test_name: string_view,
    ) {
        if !self.use_crashing_inputs {
            *ret.m() = vector::new();
            return;
        }
        get_inputs(
            ret,
            self.corpus_path_for_test_binary.to_basic_string_view(),
            test_name,
            string_view::of(c"crashing"),
        );
    }

    /// Returns set of all corpus inputs from `corpus_database` for a fuzz test.
    pub unsafe fn get_coverage_inputs_if_any(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        test_name: string_view,
    ) {
        get_inputs(
            ret,
            self.corpus_path_for_test_binary.to_basic_string_view(),
            test_name,
            string_view::of(c"coverage"),
        );
    }
}
