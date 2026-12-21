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
// From third_party/abseil-cpp/absl/base/internal/errno_saver.h

use rt::{Place as _, Ptr, Text as _};

/// `ErrnoSaver` captures the value of `errno` upon construction and restores it
/// upon deletion.  It is used in low-level code and must be super fast.  Do not
/// add instrumentation, even in debug modes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrnoSaver {
    pub saved_errno: i32,
}
