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

use crate::lib::absl::base::internal::atomic_hook::AtomicHook;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::atomic::{AtomicBaseFn, CxxAtomicImplFn, __cxx_atomic_base_impl};
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string_view::string_view;
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::AtomicPtr;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[cfg(not(feature = "libv8.so"))]
pub static STORAGE: rt::Global<
    AtomicHook<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>,
> = rt::Global::new(AtomicHook::<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>> {
    hook: AtomicPtr::<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>> {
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
                                    >::dummy_function_plain,
                                ),
                        },
                    _of: PhantomData,
                },
            _of: PhantomData,
        },
    },
    default_fn: Some(
        AtomicHook::<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>::dummy_function_plain,
    ),
});

/// Sets the global payload printer. Only one printer should be set per process.
/// If multiple printers are set, it's undefined which one will be used.
pub unsafe fn set_status_payload_printer(
    printer: Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
) {
    STORAGE.p().store(printer);
}

/// Returns the global payload printer if previously set, otherwise `nullptr`.
pub unsafe fn get_status_payload_printer() -> Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>
{
    STORAGE.p().load()
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/third_party/abseil_cpp/absl/status/status_payload_printer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
