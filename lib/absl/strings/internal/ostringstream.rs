// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/strings/internal/ostringstream.h

use crate::lib::ios::ios;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

/// The same as std::ostringstream but appends to a user-specified std::string,
/// and is faster. It is ~70% faster to create, ~50% faster to write to, and
/// completely free to extract the result std::string.
///
///   std::string s;
///   OStringStream strm(&s);
///   strm << 42 << ' ' << 3.14;  // appends to `s`
///
/// The stream object doesn't have to be named. Starting from C++11 operator<<
/// works with rvalues of std::ostream.
///
///   std::string s;
///   OStringStream(&s) << 42 << ' ' << 3.14;  // appends to `s`
///
/// OStringStream is faster to create than std::ostringstream but it's still
/// relatively slow. Avoid creating multiple streams where a single stream will
/// do.
///
/// Creates unnecessary instances of OStringStream: slow.
///
///   std::string s;
///   OStringStream(&s) << 42;
///   OStringStream(&s) << ' ';
///   OStringStream(&s) << 3.14;
///
/// Creates a single instance of OStringStream and reuses it: fast.
///
///   std::string s;
///   OStringStream strm(&s);
///   strm << 42;
///   strm << ' ';
///   strm << 3.14;
///
/// Note: flush() has no effect. No reason to call it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OStringStream {
    pub vptr: Ptr<rt::Table>,
    pub buf: OStringStreamStreambuf,
    pub base: ios,
}

rt::derives!(OStringStream, base: ios);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OStringStreamStreambuf {
    pub base: streambuf,
    pub str_: Ptr<string>,
}

rt::derives!(OStringStreamStreambuf, base: streambuf);
