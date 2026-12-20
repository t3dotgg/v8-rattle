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
// From third_party/abseil-cpp/absl/status/status_payload_printer.cc
// What libv8.so has in another form than third_party/abseil_cpp/absl/status/status_payload_printer.rs, or alone.

use super::*;
use crate::lib::atomic::AtomicPtrFn;

pub static STORAGE: rt::Global<
    AtomicHook<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>,
> = rt::Global::new(AtomicHook::<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>> {
    hook: AtomicPtrFn {
        base: AtomicBaseFn {
            __a:
                CxxAtomicImplFn {
                    base:
                        __cxx_atomic_base_impl::<
                            Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
                        > {
                            __a_value:
                                Some(
                                    AtomicHook::<
                                        Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
                                    >::dummy_function,
                                ),
                        },
                    _of: std::marker::PhantomData,
                },
            _of: std::marker::PhantomData,
        },
        _of: std::marker::PhantomData,
    },
    default_fn: Some(
        AtomicHook::<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>::dummy_function,
    ),
});
