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
// From third_party/abseil-cpp/absl/base/internal/atomic_hook.h

use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_ec1d5;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;

impl base_internal_AtomicHook_fn_ec1d5 {
    // Invokes the registered callback.  If no callback has yet been registered, a
    // default-constructed object of the appropriate type is returned instead.
    #[inline]
    pub unsafe fn call_LogSeverity_b945(
        this: *const Self,
        args: *mut LogSeverity,
        args_2: *const *const i8,
        args_3: *mut i32,
        args_4: *mut string,
    ) {
        rt::known(Self::DoLoad(this))(*args, *args_2, *args_3, args_4);
    }
}
