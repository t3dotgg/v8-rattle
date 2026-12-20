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
// What libv8.so has in another form than lib/absl/base/internal/atomic_hook.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

/// `AtomicHook` is a helper class, templatized on a raw function pointer type,
/// for implementing Abseil customization hooks.  It is a callable object that
/// dispatches to the registered hook.  Objects of type `AtomicHook` must have
/// static or thread storage duration.
///
/// A default constructed object performs a no-op (and returns a default
/// constructed object) if no hook has been registered.
///
/// Hooks can be pre-registered via constant initialization, for example:
///
/// ABSL_INTERNAL_ATOMIC_HOOK_ATTRIBUTES static AtomicHook<void(*)()>
///     my_hook(default_action);
///
/// and then changed at runtime via a call to `Store()`.
///
/// Reads and writes guarantee memory_order_acquire/memory_order_release
/// semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicHook<T> {
    pub hook: AtomicPtr<T, __cxx_atomic_base_impl<T>>,
    pub default_fn: T,
}
