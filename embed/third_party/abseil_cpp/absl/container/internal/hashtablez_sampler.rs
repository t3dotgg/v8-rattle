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
// File: hashtablez_sampler.h
// -----------------------------------------------------------------------------
//
// This header file defines the API for a low level library to sample hashtables
// and collect runtime statistics about them.
//
// `HashtablezSampler` controls the lifecycle of `HashtablezInfo` objects which
// store information about a single sample.
//
// `Record*` methods store information into samples.
// `Sample()` and `Unsample()` make use of a single global sampler with
// properties controlled by the flags hashtablez_enabled,
// hashtablez_sample_rate, and hashtablez_max_samples.
//
// WARNING
//
// Using this sampling API may cause sampled Swiss tables to use the global
// allocator (operator `new`) in addition to any custom allocator.  If you
// are using a table in an unusual circumstance where allocation or calling a
// linux syscall is unacceptable, this could interfere.
//
// This utility is internal-only. Use at your own risk.
//
// From third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc, third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/hashtablez_sampler.rs, or alone.

use super::*;
use crate::lib::atomic::CxxAtomicBaseImplFn;

pub static G_HASHTABLEZ_CONFIG_LISTENER: rt::Global<AtomicPtr<Option<unsafe extern "C" fn()>, CxxAtomicBaseImplFn>> =
    rt::Global::zeroed();

pub unsafe fn trigger_hashtablez_config_listener() {
    let listener = __atomic_base::<Option<unsafe extern "C" fn()>, CxxAtomicBaseImplFn>::load_fn(
        G_HASHTABLEZ_CONFIG_LISTENER.p() as *const __atomic_base<Option<unsafe extern "C" fn()>, CxxAtomicBaseImplFn>,
        MEMORY_ORDER_ACQUIRE,
    );
    if listener.is_some() {
        rt::known(listener)();
    }
}

pub unsafe fn set_hashtablez_config_listener(l: Option<unsafe extern "C" fn()>) {
    __atomic_base::<Option<unsafe extern "C" fn()>, CxxAtomicBaseImplFn>::store_fn(
        G_HASHTABLEZ_CONFIG_LISTENER.p() as *mut __atomic_base<Option<unsafe extern "C" fn()>, CxxAtomicBaseImplFn>,
        l,
        MEMORY_ORDER_RELEASE,
    );
}
