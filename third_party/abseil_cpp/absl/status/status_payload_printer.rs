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

use crate::lib::absl::base::internal::atomic_hook::AtomicHook_2;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::atomic::{AtomicBaseFn, AtomicFn, CxxAtomicBaseImplFn, CxxAtomicImplFn};
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;

pub static STORAGE: rt::Global<AtomicHook_2> = rt::Global::new(AtomicHook_2 {
    hook: AtomicFn {
        base: AtomicBaseFn {
            __a: CxxAtomicImplFn {
                base: CxxAtomicBaseImplFn { __a_value: Some(AtomicHook_2::dummy_function) },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    default_fn: Some(AtomicHook_2::dummy_function),
});

/// Sets the global payload printer. Only one printer should be set per process.
/// If multiple printers are set, it's undefined which one will be used.
pub unsafe fn set_status_payload_printer(
    printer: Option<unsafe fn(*mut OptionalStringBasicString, basic_string_view<i8, CharTraitsI8>, *const Cord)>,
) {
    AtomicHook_2::store(STORAGE.p(), printer);
}

/// Returns the global payload printer if previously set, otherwise `nullptr`.
pub unsafe fn get_status_payload_printer()
-> Option<unsafe fn(*mut OptionalStringBasicString, basic_string_view<i8, CharTraitsI8>, *const Cord)> {
    AtomicHook_2::load(STORAGE.p())
}
