// Copyright 2018 The Abseil Authors.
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
// File: leak_check.h
// -----------------------------------------------------------------------------
//
// This file contains functions that affect leak checking behavior within
// targets built with the LeakSanitizer (LSan), a memory leak detector that is
// integrated within the AddressSanitizer (ASan) as an additional component, or
// which can be used standalone. LSan and ASan are included (or can be provided)
// as additional components for most compilers such as Clang, gcc and MSVC.
// Note: this leak checking API is not yet supported in MSVC.
// Leak checking is enabled by default in all ASan builds.
//
// https://clang.llvm.org/docs/LeakSanitizer.html
// https://github.com/google/sanitizers/wiki/AddressSanitizerLeakSanitizer
//
// GCC and Clang both automatically enable LeakSanitizer when AddressSanitizer
// is enabled. To use the mode, simply pass `-fsanitize=address` to both the
// compiler and linker. An example Bazel command could be
//
//   $ bazel test --copt=-fsanitize=address --linkopt=-fsanitize=address ...
//
// GCC and Clang auto support a standalone LeakSanitizer mode (a mode which does
// not also use AddressSanitizer). To use the mode, simply pass
// `-fsanitize=leak` to both the compiler and linker. Since GCC does not
// currently provide a way of detecting this mode at compile-time, GCC users
// must also pass -DLEAK_SANITIZER to the compiler. An example Bazel command
// could be
//
//   $ bazel test --copt=-DLEAK_SANITIZER --copt=-fsanitize=leak
//     --linkopt=-fsanitize=leak ...
//
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/debugging/leak_check.h

use crate::imports::do_ignore_leak;
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

/// ignore_leak()
///
/// Instruct the leak sanitizer to ignore leak warnings on the object referenced
/// by the passed pointer, as well as all heap objects transitively referenced
/// by it. The passed object pointer can point to either the beginning of the
/// object or anywhere within it.
///
/// Example:
///
///   static T* obj = ignore_leak(new T(...));
///
/// If the passed `ptr` does not point to an actively allocated object at the
/// time `ignore_leak()` is called, the call is a no-op; if it is actively
/// allocated, leak sanitizer will assume this object is referenced even if
/// there is no actual reference in user memory.
pub unsafe fn ignore_leak(ptr: Ptr<string>) -> Ptr<string> {
    do_ignore_leak(ptr.raw() as *const rt::c_void);
    ptr
}
