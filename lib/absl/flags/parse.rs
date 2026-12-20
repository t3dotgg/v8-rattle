//
// Copyright 2019 The Abseil Authors.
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
// -----------------------------------------------------------------------------
// File: parse.h
// -----------------------------------------------------------------------------
//
// This file defines the main parsing function for Abseil flags:
// `absl::ParseCommandLine()`.
//
// From third_party/abseil-cpp/absl/flags/parse.h

use crate::include::v8_maybe::Destroy;
use crate::lib::string::string;

/// This type represent information about an unrecognized flag in the command
/// line.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnrecognizedFlag {
    /// This field indicates where we found this flag: on the original command line
    /// or read in some flag file.
    pub source: UnrecognizedFlagSource,
    /// Name of the flag we did not recognize in --flag_name=value or --flag_name.
    pub flag_name: string,
}

impl UnrecognizedFlag {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).flag_name); }
}

rt::forward!(UnrecognizedFlag as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub type UnrecognizedFlagSource = u32;
impl UnrecognizedFlag {
    pub const FROM_ARGV: UnrecognizedFlagSource = 0;
    pub const FROM_FLAGFILE: UnrecognizedFlagSource = 1;
}
