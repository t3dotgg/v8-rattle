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

use crate::lib::__atomic::atomic::{__Cr___atomic_base_fn_0_cc2b2, __Cr_atomic_fn_1879e};
use crate::lib::__atomic::support::__Cr___cxx_atomic_impl_fn_634f4;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_fn_5cd89;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_7630f;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;

pub static storage: rt::Global<base_internal_AtomicHook_fn_7630f> =
    rt::Global::new(base_internal_AtomicHook_fn_7630f {
        hook_: __Cr_atomic_fn_1879e {
            base: __Cr___atomic_base_fn_0_cc2b2 {
                __a_: __Cr___cxx_atomic_impl_fn_634f4 {
                    base: __Cr___cxx_atomic_base_impl_fn_5cd89 {
                        __a_value: Some(base_internal_AtomicHook_fn_7630f::DummyFunction),
                    },
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            },
        },
        default_fn_: Some(base_internal_AtomicHook_fn_7630f::DummyFunction),
    });

/// Sets the global payload printer. Only one printer should be set per process.
/// If multiple printers are set, it's undefined which one will be used.
pub unsafe fn SetStatusPayloadPrinter(
    printer: Option<
        unsafe fn(
            *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
            basic_string_view<i8, char_traits_i8>,
            *const Cord,
        ),
    >,
) {
    base_internal_AtomicHook_fn_7630f::Store(storage.p(), printer);
}

/// Returns the global payload printer if previously set, otherwise `nullptr`.
pub unsafe fn GetStatusPayloadPrinter() -> Option<
    unsafe fn(
        *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        basic_string_view<i8, char_traits_i8>,
        *const Cord,
    ),
> {
    base_internal_AtomicHook_fn_7630f::Load(storage.p())
}
