// Copyright 2026 The Abseil Authors.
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
// File: stringify_stream.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/strings/internal/stringify_stream.h

use crate::lib::ostream::ostream;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifyStream {
    /// Abseil "stringify sink" concept (stringify_sink.h)
    pub sink: StringifyStreamSink,
}

/// Abseil "stringify sink" concept (stringify_sink.h)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifyStreamSink {
    pub os: Ptr<ostream>,
}

impl StringifyStream {
    /// Constructor: adapts (but does not take ownership of) some underlying
    /// std::ostream instance.
    #[inline]
    pub unsafe fn new(os: Ptr<ostream>) -> Self { Self { sink: StringifyStreamSink { os } } }
}
