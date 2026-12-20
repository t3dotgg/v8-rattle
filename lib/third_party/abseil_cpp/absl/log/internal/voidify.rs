// Copyright 2022 The Abseil Authors.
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
// File: log/internal/voidify.h
// -----------------------------------------------------------------------------
//
// This class does the dispatching of the completed `absl::LogEntry` to
// applicable `absl::LogSink`s, and is used to explicitly ignore values in the
// conditional logging macros. This avoids compiler warnings like "value
// computed is not used" and "statement has no effect".
//
// From third_party/abseil-cpp/absl/log/internal/voidify.h

use crate::imports::log_internal_Flush;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Voidify {
    pub _empty: u8,
}

impl Voidify {
    /// This has to be an operator with a precedence lower than << but higher than
    /// ?:
    #[inline]
    #[cold]
    pub unsafe fn op_land_LogMessage_ref(self, message: *mut LogMessage) {
        // The dispatching of the completed `absl::LogEntry` to applicable
        // `absl::LogSink`s happens here.
        log_internal_Flush(message);
    }
}
