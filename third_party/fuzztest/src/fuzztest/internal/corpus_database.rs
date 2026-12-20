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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_cat::StrCat;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::io::ListDirectory;

pub unsafe fn GetInputs(
    ret: *mut vector_string,
    corpus_path_for_test_binary: string_view,
    test_name: string_view,
    subdir: string_view,
) {
    if corpus_path_for_test_binary.__Cr_empty_const_13357() {
        *ret = vector_string::__Cr_new_5aa64();
        return;
    }
    {
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        let mut t_5 = rt::room!(AlphaNum);
        let mut t_6 = rt::room!(AlphaNum);
        rt::temp!(t_1, string);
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
        ListDirectory(ret, string::to_string_view(t_1.live()));
    }
}

impl CorpusDatabase {
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        database_path: string_view,
        binary_identifier: string_view,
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
    pub database_path: string_view,
    pub binary_identifier: string_view,
}

impl CorpusDatabase_ctor_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self) {
        if (*this).database_path.__Cr_empty_const_13357() {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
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
    pub unsafe fn ctor(this: *mut Self, configuration: *const Configuration) {
        Self::ctor_string_view(
            this,
            string::to_string_view(&raw const (*configuration).corpus_database),
            string::to_string_view(&raw const (*configuration).binary_identifier),
            (*configuration).reproduce_findings_as_separate_tests,
        );
    }

    pub unsafe fn GetRegressionInputs(ret: *mut vector_string, this: *const Self, test_name: string_view) {
        GetInputs(
            ret,
            string::to_string_view(&raw const (*this).corpus_path_for_test_binary_),
            test_name,
            string_view { __data_: c"regression".as_ptr(), __size_: 10 },
        );
    }

    pub unsafe fn GetCrashingInputsIfAny(ret: *mut vector_string, this: *const Self, test_name: string_view) {
        if !(*this).use_crashing_inputs_ {
            *ret = vector_string::__Cr_new_5aa64();
            return;
        }
        GetInputs(
            ret,
            string::to_string_view(&raw const (*this).corpus_path_for_test_binary_),
            test_name,
            string_view { __data_: c"crashing".as_ptr(), __size_: 8 },
        );
    }

    pub unsafe fn GetCoverageInputsIfAny(ret: *mut vector_string, this: *const Self, test_name: string_view) {
        GetInputs(
            ret,
            string::to_string_view(&raw const (*this).corpus_path_for_test_binary_),
            test_name,
            string_view { __data_: c"coverage".as_ptr(), __size_: 8 },
        );
    }
}

// Encapsulates a file-system-based corpus database that contains the coverage,
// regression, and crashing inputs for each fuzz test in a test binary.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CorpusDatabase {
    pub corpus_path_for_test_binary_: string,
    pub use_crashing_inputs_: bool,
}

impl rt::Destroy for CorpusDatabase {
    #[inline(always)]
    unsafe fn destroy(this: *mut CorpusDatabase) { CorpusDatabase::dtor(this) }
}

impl CorpusDatabase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).corpus_path_for_test_binary_); }

    #[inline]
    pub unsafe fn use_crashing_inputs(this: *const Self) -> bool { (*this).use_crashing_inputs_ }
}
